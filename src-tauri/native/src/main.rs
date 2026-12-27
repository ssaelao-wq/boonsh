//! boonsh's native window (milestone 2 of the hybrid plan): a Slint window that calls boonsh-core directly, no
//! WebView. First slice: path bar, folder tree, file list (drawn only for the rows in view by Slint's ListView),
//! status bar, live refresh. Everything on screen is driven from the UI thread through `STATE`.

use boonsh_core::{dir_watch, drives, frequent, listing, localtime, paste};
use std::collections::HashMap;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::path::Path;

slint::slint! {
    import { ListView, LineEdit, Button, Palette } from "std-widgets.slint";

    // boonsh's colours (src/index.css :root and .light-theme); Pal.dark is set from `--dark` at start
    export global Pal {
        in-out property <bool> dark: false;
        out property <color> main: dark ? #000000 : #ffffff;
        out property <color> panel: dark ? #09090b : #f4f4f5;
        out property <color> panel2: dark ? #121215 : #e4e4e7;
        out property <color> hover: dark ? #1e1e24 : #d4d4d8;
        out property <color> selected: dark ? #27272a : #cbd5e1;
        out property <color> border: dark ? #27272a : #cbd5e1;
        out property <color> text: dark ? #ffffff : #000000;
        out property <color> muted: dark ? #a1a1aa : #1e293b;
        out property <color> st-count: dark ? #38bdf8 : #0369a1;
        out property <color> st-select: dark ? #fbbf24 : #b45309;
        out property <color> dim: dark ? #71717a : #475569;
        out property <image> folder: dark ? @image-url("../assets/folder-dark.svg") : @image-url("../assets/folder-light.svg");
    }

    // a header button as in HeaderBar.tsx: 14 px icon, padding 4px 5px, hover / active backgrounds
    component IconBtn inherits Rectangle {
        in property <image> icon;
        in property <length> glyph: 14px;
        in property <bool> active;
        in property <color> tint: transparent;
        callback clicked;
        width: glyph + 12px; height: 38px;
        btn := Rectangle {
            width: parent.width; height: root.glyph + 10px; y: (parent.height - self.height) / 2;
            border-radius: 4px;
            background: root.active ? Pal.selected : (ta.has-hover ? Pal.hover : transparent);
            border-width: 1px; border-color: root.active ? Pal.text : transparent;
            Image { source: root.icon; width: root.glyph; height: root.glyph; x: (parent.width - self.width) / 2; y: (parent.height - self.height) / 2; colorize: root.tint; }
            ta := TouchArea { clicked => { root.clicked(); } }
        }
    }
    component Divider inherits Rectangle {
        width: 9px; height: 38px;
        Rectangle { width: 1px; height: 16px; background: Pal.border; }
    }

    struct Crumb { label: string, path: string }
    struct Row { name: string, size: string, date: string, is_dir: bool, has-pic: bool, pic: image, icon-light: image, icon-dark: image }
    struct TreeRow { name: string, usage: string, depth: int, expanded: bool, has-kids: bool, current: bool, kind: int, icon-light: image, icon-dark: image, drive-light: color, drive-dark: color }
    struct Cell { index: int, name: string, detail: string, date: string, is_dir: bool, thumb: bool, has-pic: bool, pic: image, text: string, icon-light: image, icon-dark: image }
    struct GridRow { cells: [Cell] }
    struct FreqRow { name: string, path: string, current: bool }
    struct Chip { label: string, path: string }

    export component App inherits Window {
        title: "boonsh - " + root.path;
        background: Pal.main;
        default-font-family: "Segoe UI";
        default-font-size: 13px;
        width: 1000px; height: 640px;
        in property <[Row]> rows;
        in property <[TreeRow]> tree;
        in property <string> path;
        in property <string> status;
        in property <string> status-sel;
        in property <[Chip]> chips;
        in property <[Crumb]> crumbs;
        in property <[FreqRow]> freq;
        in property <[GridRow]> grid;
        in property <[GridRow]> folder-chips;
        in property <int> nd: 0;
        out property <length> strip-h: root.view == 2 && root.folder-chips.length > 0 ? min(root.folder-chips.length * 36px + 14px, 170px) : 0px;
        in-out property <int> view: 0;
        in-out property <int> cols: 1;
        out property <length> grid-w: file-area.width - 16px;
        callback set-view(int);
        in property <[bool]> marks;
        in-out property <bool> ctrl-down;
        in-out property <bool> shift-down;
        callback select-click(int, bool, bool);
        callback select-all();
        in-out property <length> cmenu-x;
        in-out property <length> cmenu-y;
        in property <[string]> menu-items;
        callback item-menu(int);
        callback menu-pick(string);
        callback new-folder-click();
        callback rename-click();
        in property <bool> dialog-input-on;
        in-out property <string> dialog-input;
        public function open-cmenu() { cmenu.show(); }
        callback cut-click();
        callback copy-click();
        callback paste-click();
        callback delete-click();
        callback dialog-choice(int, bool);
        in property <bool> dialog-open;
        in property <string> dialog-title;
        in property <string> dialog-text;
        in property <[string]> dialog-buttons;
        in property <string> dialog-check-text;
        in-out property <bool> dialog-check;
        public function focus-keys() { keys.focus(); }
        callback grid-width(length);
        callback grid-scrolled(int, int);
        in-out property <string> menu-path;
        in-out property <length> menu-x;
        in-out property <length> menu-y;
        callback freq-remove(string);
        in-out property <bool> editing;
        callback refresh-click();
        callback chip-click(string);
        in-out property <int> selected: -1;
        in property <int> sort-col;
        in property <bool> sort-asc: true;
        callback sort-by(int);
        init => { Palette.color-scheme = Pal.dark ? ColorScheme.dark : ColorScheme.light; }
        callback navigate-to(string);
        callback go-up();
        callback open-row(int);
        callback select-row(int);
        callback move-selection(int);
        callback tree-click(int);
        callback tree-toggle(int);

        VerticalLayout {
            // header, as in HeaderBar.tsx: actions | breadcrumb path | search | view / panel buttons
            Rectangle {
                height: 38px; background: Pal.panel;
                Rectangle { y: parent.height - 1px; height: 1px; background: Pal.border; }
                HorizontalLayout {
                    padding-left: 8px; padding-right: 8px; spacing: 8px;
                    HorizontalLayout {
                        spacing: 1px; alignment: start; horizontal-stretch: 0;
                        IconBtn { icon: @image-url("../assets/icons/folder-up.svg"); glyph: 16px; clicked => { root.go-up(); } }
                        IconBtn { icon: @image-url("../assets/icons/refresh-cw.svg"); clicked => { root.refresh-click(); } }
                        Divider {}
                        IconBtn { icon: @image-url("../assets/icons/plus.svg"); clicked => { root.new-folder-click(); } }
                        Divider {}
                        IconBtn { icon: @image-url("../assets/icons/scissors.svg"); clicked => { root.cut-click(); } }
                        IconBtn { icon: @image-url("../assets/icons/copy.svg"); clicked => { root.copy-click(); } }
                        IconBtn { icon: @image-url("../assets/icons/clipboard-paste.svg"); clicked => { root.paste-click(); } }
                        IconBtn { icon: @image-url("../assets/icons/trash-2.svg"); clicked => { root.delete-click(); } }
                    }
                    Rectangle { horizontal-stretch: 1; min-width: 120px;
                      Rectangle {
                        width: parent.width; height: 28px; y: (parent.height - self.height) / 2; clip: true;
                        background: Pal.panel2; border-width: 1px; border-color: Pal.border; border-radius: 4px;
                        if !root.editing : Rectangle {
                            TouchArea { clicked => { root.editing = true; } }
                            HorizontalLayout {
                                padding-left: 6px; padding-right: 8px; spacing: 2px; alignment: stretch;
                                for c[i] in root.crumbs : HorizontalLayout {
                                    spacing: 2px;
                                    if i > 0 : Image { source: @image-url("../assets/icons/chevron-right.svg"); width: 12px; height: 12px; y: (parent.height - self.height) / 2; colorize: Pal.muted; }
                                    Rectangle {
                                        width: seg.preferred-width + 10px; height: 22px; y: 2px; border-radius: 3px;
                                        background: seg-ta.has-hover ? Pal.hover : transparent;
                                        seg := Text { x: 5px; text: c.label; color: Pal.text; font-family: "Cascadia Code"; font-size: 12px; vertical-alignment: center; height: parent.height; }
                                        seg-ta := TouchArea { clicked => { root.navigate-to(c.path); } }
                                    }
                                }
                                Rectangle { horizontal-stretch: 1; }
                                Image { source: @image-url("../assets/icons/pencil.svg"); width: 12px; height: 12px; y: (parent.height - self.height) / 2; colorize: Pal.dim; }
                            }
                        }
                        if root.editing : edit-scope := FocusScope {
                            key-pressed(e) => { if (e.text == Key.Escape) { root.editing = false; accept } else { reject } }
                            TextInput {
                                x: 8px; width: parent.width - 16px; height: parent.height;
                                text: root.path; color: Pal.text; font-family: "Cascadia Code"; font-size: 12px; vertical-alignment: center;
                                init => { self.focus(); self.select-all(); }
                                accepted => { root.editing = false; root.navigate-to(self.text); }
                                changed has-focus => { if (!self.has-focus) { root.editing = false; } }
                            }
                        }
                      }
                    }
                    HorizontalLayout {
                        spacing: 1px; horizontal-stretch: 0;
                        IconBtn { icon: @image-url("../assets/icons/search.svg"); }
                    }
                    HorizontalLayout {
                        spacing: 1px; alignment: start; horizontal-stretch: 0;
                        IconBtn { icon: @image-url("../assets/icons/layout-list.svg"); active: root.view == 0; clicked => { root.set-view(0); } }
                        IconBtn { icon: @image-url("../assets/icons/layout-grid.svg"); active: root.view == 1; clicked => { root.set-view(1); } }
                        IconBtn { icon: @image-url("../assets/icons/grid-3x3.svg"); active: root.view == 2; clicked => { root.set-view(2); } }
                        Divider {}
                        IconBtn { icon: @image-url("../assets/icons/folder-tree.svg"); active: true; }
                        IconBtn { icon: @image-url("../assets/icons/columns-2.svg"); }
                        IconBtn { icon: @image-url("../assets/icons/smartphone.svg"); }
                        IconBtn { icon: @image-url("../assets/icons/eye.svg"); }
                        IconBtn { icon: @image-url("../assets/icons/terminal.svg"); }
                        IconBtn { icon: @image-url("../assets/icons/command.svg"); }
                        IconBtn { icon: @image-url("../assets/icons/settings.svg"); }
                        Divider {}
                        IconBtn {
                            icon: Pal.dark ? @image-url("../assets/icons/sun.svg") : @image-url("../assets/icons/moon.svg");
                            clicked => { Pal.dark = !Pal.dark; Palette.color-scheme = Pal.dark ? ColorScheme.dark : ColorScheme.light; }
                        }
                        IconBtn { icon: @image-url("../assets/icons/sparkles.svg"); }
                    }
                }
            }
            Rectangle {
                height: 34px; background: Pal.panel2;
                HorizontalLayout {
                    padding-left: 10px; padding-right: 10px; padding-top: 5px; padding-bottom: 5px; spacing: 6px;
                    Text { text: "QUICK ACCESS:"; color: Pal.muted; vertical-alignment: center; font-size: 12px; }
                    for c in root.chips : Rectangle {
                        width: label.preferred-width + 34px; border-radius: 4px; background: chip-ta.has-hover ? Pal.hover : Pal.panel; border-width: 1px; border-color: Pal.border;
                        Image { x: 8px; y: 6px; width: 16px; height: 16px; source: Pal.folder; }
                        label := Text { x: 28px; text: c.label; color: Pal.text; vertical-alignment: center; height: parent.height; }
                        chip-ta := TouchArea { clicked => { root.chip-click(c.path); } }
                    }
                    Rectangle { horizontal-stretch: 1; }
                }
            }
            HorizontalLayout {
                // folder tree
                // left column: Frequently Accessed above the Folder Tree (FrequentPanel.tsx / FolderTree.tsx)
                Rectangle {
                    width: 260px;
                    background: Pal.panel;
                    VerticalLayout {
                        Rectangle {
                            height: 25px; background: Pal.panel;
                            Text { x: 8px; text: "FREQUENTLY ACCESSED"; color: Pal.muted; font-size: 11px; vertical-alignment: center; height: parent.height; }
                            Rectangle { y: parent.height - 1px; height: 1px; background: Pal.border; }
                        }
                        VerticalLayout {
                            padding-top: 2px; padding-bottom: 2px;
                            if root.freq.length == 0 : Text { text: "Folders you open often will show up here."; color: Pal.dim; font-size: 11px; x: 10px; height: 26px; vertical-alignment: center; }
                            for f in root.freq : Rectangle {
                                height: 24px;
                                background: f.current ? Pal.selected : (fta.has-hover ? Pal.hover : transparent);
                                if f.current : Rectangle { x: 0; width: 2px; background: Pal.text; }
                                Image { x: 8px; y: 4px; width: 16px; height: 16px; source: Pal.folder; }
                                Text { x: 30px; width: parent.width - 36px; text: f.name; color: Pal.text; font-size: 12px; overflow: elide; vertical-alignment: center; height: parent.height; }
                                fta := TouchArea {
                                    clicked => { root.navigate-to(f.path); }
                                    pointer-event(e) => {
                                        if (e.button == PointerEventButton.right && e.kind == PointerEventKind.up) {
                                            root.menu-path = f.path;
                                            root.menu-x = self.absolute-position.x + self.mouse-x;
                                            root.menu-y = self.absolute-position.y + self.mouse-y;
                                            menu.show();
                                        }
                                    }
                                }
                            }
                        }
                        Rectangle {
                            height: 26px; background: Pal.panel;
                            Rectangle { y: 0; height: 1px; background: Pal.border; }
                            Text { x: 8px; text: "FOLDER TREE"; color: Pal.muted; font-size: 11px; vertical-alignment: center; height: parent.height; }
                            Rectangle { y: parent.height - 1px; height: 1px; background: Pal.border; }
                        }
                        tree-list := ListView {
                            for t[i] in root.tree : Rectangle {
                                height: 24px;
                                background: t.current ? Pal.selected : (tta.has-hover ? Pal.hover : transparent);
                                if t.current : Rectangle { x: 0; width: 2px; background: Pal.text; }
                                // caret (or an empty space as wide), icon, name -- as FolderTree.tsx
                                if t.has-kids : Image { x: 6px + t.depth * 16px; y: 5px; width: 13px; height: 13px; colorize: Pal.muted;
                                    source: t.expanded ? @image-url("../assets/icons/chevron-down.svg") : @image-url("../assets/icons/chevron-right.svg"); }
                                if t.kind == 0 : Image { x: 6px + t.depth * 16px + 17px; y: 4px; width: 16px; height: 16px; source: Pal.dark ? t.icon-dark : t.icon-light; }
                                if t.kind == 1 : Image { x: 6px + t.depth * 16px + 19px; y: 5px; width: 13px; height: 13px; source: @image-url("../assets/icons/hard-drive.svg"); colorize: Pal.dark ? t.drive-dark : t.drive-light; }
                                if t.kind == 2 : Image { x: 6px + t.depth * 16px + 19px; y: 5px; width: 13px; height: 13px; source: @image-url("../assets/icons/monitor.svg"); colorize: Pal.text; }
                                tname := Text { x: 6px + t.depth * 16px + 41px; text: t.name; color: Pal.text; font-size: 12px; vertical-alignment: center; height: parent.height; overflow: elide; width: min(self.preferred-width, parent.width - self.x - 4px); }
                                if t.usage != "" : Text { x: tname.x + tname.width + 6px; text: t.usage; color: Pal.dim; font-size: 11px; vertical-alignment: center; height: parent.height; overflow: elide; width: max(0px, parent.width - self.x - 4px); }
                                TouchArea { x: 0; width: 6px + t.depth * 16px + 17px; clicked => { root.tree-toggle(i); } }
                                tta := TouchArea { x: 6px + t.depth * 16px + 17px; width: parent.width - self.x; clicked => { root.tree-click(i); } }
                            }
                        }
                    }
                }
                // file list
                VerticalLayout {
                    Rectangle {
                        height: root.view == 0 ? 26px : 0px; visible: root.view == 0; background: Pal.panel2;
                        HorizontalLayout {
                            spacing: 8px; padding-left: 8px; padding-right: 8px;
                            Rectangle { horizontal-stretch: 3; Text { text: "Name" + (root.sort-col == 0 ? (root.sort-asc ? " ↑" : " ↓") : ""); x: 0; horizontal-alignment: left; color: Pal.text; vertical-alignment: center; height: parent.height; font-weight: 600; } TouchArea { clicked => { root.sort-by(0); } } }
                            Rectangle { width: 90px; Text { text: "Size" + (root.sort-col == 1 ? (root.sort-asc ? " ↑" : " ↓") : ""); width: parent.width; horizontal-alignment: right; color: Pal.text; vertical-alignment: center; height: parent.height; font-weight: 600; } TouchArea { clicked => { root.sort-by(1); } } }
                            Rectangle { width: 140px; Text { text: "Date modified" + (root.sort-col == 2 ? (root.sort-asc ? " ↑" : " ↓") : ""); x: 0; color: Pal.text; vertical-alignment: center; height: parent.height; font-weight: 600; } TouchArea { clicked => { root.sort-by(2); } } }
                        }
                    }
                    file-area := Rectangle {
                    changed width => { root.grid-width(self.width - 16px); }
                    TouchArea { pointer-event(e) => { if (e.button == PointerEventButton.right && e.kind == PointerEventKind.up) { root.cmenu-x = self.absolute-position.x + self.mouse-x; root.cmenu-y = self.absolute-position.y + self.mouse-y; root.item-menu(-1); } } }
                    if root.view == 2 && root.folder-chips.length > 0 : Rectangle {
                        y: 0px; height: root.strip-h; background: Pal.panel;
                        Rectangle { y: parent.height - 1px; height: 1px; background: Pal.border; }
                        ListView {
                            y: 4px; height: parent.height - 5px;
                            for cr in root.folder-chips : Rectangle {
                                height: 36px;
                                for c[k] in cr.cells : Rectangle {
                                    x: 12px + k * 186px; y: 3px; width: 180px; height: 30px;
                                    border-radius: 4px; border-width: 1px;
                                    background: root.marks[c.index] ? Pal.selected : Pal.panel2;
                                    border-color: root.marks[c.index] ? Pal.text : (chta.has-hover ? Pal.muted : Pal.border);
                                    Image { x: 9px; y: 6px; width: 16px; height: 16px; source: Pal.dark ? c.icon-dark : c.icon-light; }
                                    Text { x: 32px; width: parent.width - 40px; height: parent.height; text: c.name; color: Pal.text; font-size: 12px; overflow: elide; vertical-alignment: center; }
                                    chta := TouchArea {
                                        clicked => { keys.focus(); root.select-click(c.index, root.ctrl-down, root.shift-down); }
                                        double-clicked => { root.open-row(c.index); }
                                    pointer-event(e) => { if (e.button == PointerEventButton.right && e.kind == PointerEventKind.up) { root.cmenu-x = self.absolute-position.x + self.mouse-x; root.cmenu-y = self.absolute-position.y + self.mouse-y; root.item-menu(c.index); } }
                                    }
                                }
                            }
                        }
                    }
                    glist := ListView {
                        y: root.strip-h; height: parent.height - root.strip-h;
                        visible: root.view != 0;
                        changed content-y => { root.grid-scrolled(Math.floor(-self.content-y / (root.view == 2 ? 132px : 70px)), Math.ceil((-self.content-y + self.visible-height) / (root.view == 2 ? 132px : 70px))); }
                        for gr in root.grid : Rectangle {
                            height: root.view == 2 ? 132px : 70px;
                            for c[k] in gr.cells : Rectangle {
                                x: 12px + k * (root.view == 2 ? 137px : 260px); y: 6px;
                                width: root.view == 2 ? 125px : 250px; height: root.view == 2 ? 120px : 62px;
                                border-radius: 6px; border-width: 1px;
                                background: root.marks[c.index] ? Pal.selected : (cta.has-hover ? Pal.hover : Pal.panel2);
                                border-color: root.marks[c.index] ? Pal.text : (cta.has-hover ? Pal.muted : Pal.border);
                                if root.view == 2 : Rectangle {
                                    x: 6px; y: 8px; width: parent.width - 12px; height: 80px; background: Pal.panel; border-width: 1px; border-color: Pal.border; border-radius: 4px; clip: true;
                                    if c.is_dir : Image { width: 40px; height: 40px; x: (parent.width - 40px) / 2; y: 20px; source: Pal.dark ? c.icon-dark : c.icon-light; }
                                    if !c.is_dir && c.text != "" : Rectangle { background: #ffffff; Text { x: 4px; y: 3px; width: parent.width - 8px; height: parent.height - 6px; text: c.text; color: #1a1a1a; font-size: 4.5px; font-family: "Cascadia Code"; wrap: char-wrap; overflow: clip; } }
                                    if !c.is_dir && c.text == "" && c.has-pic : Image { source: c.pic; image-fit: contain; width: c.thumb ? parent.width - 6px : 36px; height: c.thumb ? parent.height - 6px : 36px; x: (parent.width - self.width) / 2; y: (parent.height - self.height) / 2; }
                                }
                                if root.view == 2 : Text { x: 6px; y: 92px; width: parent.width - 12px; height: 26px; text: c.name; color: Pal.text; font-size: 12px; wrap: word-wrap; overflow: elide; horizontal-alignment: center; vertical-alignment: top; }
                                if root.view == 1 : Rectangle {
                                    x: 12px; y: 9px; width: 42px; height: 42px; background: Pal.panel; border-width: 1px; border-color: Pal.border; border-radius: 4px; clip: true;
                                    if c.is_dir : Image { width: 28px; height: 28px; x: 6px; y: 6px; source: Pal.dark ? c.icon-dark : c.icon-light; }
                                    if !c.is_dir && c.has-pic : Image { source: c.pic; image-fit: contain; width: c.thumb ? 38px : 28px; height: c.thumb ? 38px : 28px; x: (parent.width - self.width) / 2; y: (parent.height - self.height) / 2; }
                                }
                                if root.view == 1 : Rectangle {
                                    x: 66px; width: parent.width - 74px; height: parent.height;
                                    Text { y: 6px; width: parent.width; text: c.name; color: Pal.text; font-size: 12px; overflow: elide; }
                                    Text { y: 24px; width: parent.width; text: c.detail; color: Pal.muted; font-size: 11px; overflow: elide; }
                                    Text { y: 39px; width: parent.width; text: c.date; color: Pal.dim; font-size: 11px; overflow: elide; }
                                }
                                cta := TouchArea {
                                    clicked => { keys.focus(); root.select-click(c.index, root.ctrl-down, root.shift-down); }
                                    double-clicked => { root.open-row(c.index); }
                                    pointer-event(e) => { if (e.button == PointerEventButton.right && e.kind == PointerEventKind.up) { root.cmenu-x = self.absolute-position.x + self.mouse-x; root.cmenu-y = self.absolute-position.y + self.mouse-y; root.item-menu(c.index); } }
                                }
                            }
                        }
                    }
                    list := ListView {
                        visible: root.view == 0;
                        changed content-y => { root.grid-scrolled(Math.floor(-self.content-y / 24px), Math.ceil((-self.content-y + self.visible-height) / 24px)); }
                        for r[i] in root.rows : Rectangle {
                            height: 24px;
                            background: root.marks[i] ? Pal.selected : (ta.has-hover ? Pal.hover : transparent);
                            HorizontalLayout {
                                spacing: 8px; padding-left: 8px; padding-right: 8px;
                                Rectangle { horizontal-stretch: 3;
                                    if r.is_dir : Image { x: 0; y: 4px; width: 16px; height: 16px; source: Pal.dark ? r.icon-dark : r.icon-light; }
                                    if !r.is_dir && r.has-pic : Image { x: 0; y: 4px; width: 16px; height: 16px; source: r.pic; }
                                    Text { x: 22px; width: parent.width - self.x; text: r.name; color: Pal.text; overflow: elide; vertical-alignment: center; height: parent.height; } }
                                Text { text: r.size; color: Pal.muted; width: 90px; horizontal-alignment: right; vertical-alignment: center; }
                                Text { text: r.date; color: Pal.muted; width: 140px; vertical-alignment: center; }
                            }
                            ta := TouchArea {
                                clicked => { keys.focus(); root.select-click(i, root.ctrl-down, root.shift-down); }
                                double-clicked => { root.open-row(i); }
                                pointer-event(e) => { if (e.button == PointerEventButton.right && e.kind == PointerEventKind.up) { root.cmenu-x = self.absolute-position.x + self.mouse-x; root.cmenu-y = self.absolute-position.y + self.mouse-y; root.item-menu(i); } }
                            }
                        }
                    }
                    }
                }
            }
            Rectangle {
                height: 24px; background: Pal.panel2;
                Text { x: 12px; text: root.status; color: Pal.st-count; font-size: 11px; font-family: "Cascadia Code"; vertical-alignment: center; height: parent.height; }
                Text { x: parent.width - self.width - 12px; width: min(self.preferred-width, parent.width / 2); text: root.status-sel; color: Pal.st-select; font-size: 11px; font-family: "Cascadia Code"; overflow: elide; vertical-alignment: center; height: parent.height; }
            }
        }
        menu := PopupWindow {
            x: root.menu-x; y: root.menu-y; width: 250px; height: 30px;
            Rectangle {
                background: Pal.panel; border-width: 1px; border-color: Pal.border; border-radius: 4px;
                Rectangle { x: 2px; y: 2px; width: parent.width - 4px; height: parent.height - 4px; border-radius: 3px; background: mta.has-hover ? Pal.hover : transparent; }
                Text { x: 10px; text: "Remove from Frequently Accessed"; color: Pal.text; font-size: 12px; vertical-alignment: center; height: parent.height; }
                mta := TouchArea { clicked => { root.freq-remove(root.menu-path); } }
            }
        }
        // keyboard: arrows, Enter, Backspace (works while the list has focus)
        keys := FocusScope {
            key-released(e) => { root.ctrl-down = e.modifiers.control; root.shift-down = e.modifiers.shift; reject }
            key-pressed(e) => {
                root.ctrl-down = e.modifiers.control; root.shift-down = e.modifiers.shift;
                if (root.dialog-open) { if (e.text == Key.Escape) { root.dialog-choice(-1, false); } accept }
                else if (e.text == Key.UpArrow) { root.move-selection(root.view == 0 ? -1 : -root.cols); accept }
                else if (e.text == Key.DownArrow) { root.move-selection(root.view == 0 ? 1 : root.cols); accept }
                else if (e.text == Key.LeftArrow && root.view != 0) { root.move-selection(-1); accept }
                else if (e.text == Key.RightArrow && root.view != 0) { root.move-selection(1); accept }
                else if (e.text == Key.Return) { root.open-row(root.selected); accept }
                else if (e.text == Key.Backspace) { root.go-up(); accept }
                else if (e.text == "\u{F705}") { root.rename-click(); accept }
                else if (e.text == Key.Delete) { root.delete-click(); accept }
                else if (e.modifiers.control && e.text == "a") { root.select-all(); accept }
                else if (e.modifiers.control && e.text == "c") { root.copy-click(); accept }
                else if (e.modifiers.control && e.text == "x") { root.cut-click(); accept }
                else if (e.modifiers.control && e.text == "v") { root.paste-click(); accept }
                else { reject }
            }
        }
        cmenu := PopupWindow {
            x: root.cmenu-x; y: root.cmenu-y; width: 190px; height: root.menu-items.length * 26px + 8px;
            Rectangle {
                background: Pal.panel; border-width: 1px; border-color: Pal.border; border-radius: 4px;
                for m[i] in root.menu-items : Rectangle {
                    x: 4px; y: 4px + i * 26px; width: parent.width - 8px; height: 26px; border-radius: 3px;
                    background: mia.has-hover ? Pal.hover : transparent;
                    Text { x: 10px; text: m; color: Pal.text; font-size: 12px; vertical-alignment: center; height: parent.height; }
                    mia := TouchArea { clicked => { root.menu-pick(m); } }
                }
            }
        }
        if root.dialog-open : Rectangle {
            background: #00000066;
            TouchArea {}
            Rectangle {
                width: 440px; height: box.preferred-height + 32px;
                x: (parent.width - self.width) / 2; y: max(40px, (parent.height - self.height) / 3);
                background: Pal.panel; border-width: 1px; border-color: Pal.border; border-radius: 8px;
                box := VerticalLayout {
                    padding: 16px; spacing: 10px;
                    Text { text: root.dialog-title; color: Pal.text; font-size: 14px; font-weight: 700; wrap: word-wrap; }
                    Text { text: root.dialog-text; color: Pal.muted; font-size: 12px; wrap: word-wrap; }
                    Rectangle {
                        visible: root.dialog-input-on; height: root.dialog-input-on ? 28px : 0px; border-width: 1px; border-color: Pal.muted; border-radius: 4px; background: Pal.panel2; clip: true;
                        Timer { running: root.dialog-input-on; interval: 40ms; triggered => { din.focus(); din.select-all(); self.running = false; } }
                        din := TextInput {
                            x: 8px; width: parent.width - 16px; height: parent.height; vertical-alignment: center;
                            text <=> root.dialog-input; color: Pal.text; font-size: 12px; single-line: true;
                            accepted => { root.dialog-choice(0, false); }
                            key-pressed(e) => { if (e.text == Key.Escape) { root.dialog-choice(-1, false); return accept; } reject }
                        }
                    }
                    if root.dialog-check-text != "" : Rectangle {
                        height: 22px;
                        Rectangle { x: 0; y: 3px; width: 16px; height: 16px; border-width: 1px; border-color: Pal.muted; border-radius: 3px; background: root.dialog-check ? Pal.text : transparent; }
                        Text { x: 24px; text: root.dialog-check-text; color: Pal.text; font-size: 12px; vertical-alignment: center; height: parent.height; }
                        TouchArea { clicked => { root.dialog-check = !root.dialog-check; } }
                    }
                    HorizontalLayout {
                        spacing: 8px; alignment: end;
                        for b[i] in root.dialog-buttons : Rectangle {
                            width: max(70px, bt.preferred-width + 24px); height: 28px; border-radius: 4px; border-width: 1px;
                            border-color: bta.has-hover ? Pal.muted : Pal.border; background: bta.has-hover ? Pal.hover : Pal.panel2;
                            bt := Text { text: b; color: Pal.text; font-size: 12px; horizontal-alignment: center; vertical-alignment: center; }
                            bta := TouchArea { clicked => { root.dialog-choice(i, root.dialog-check); } }
                        }
                    }
                }
            }
        }
        public function reset-grid-scroll() { glist.content-y = 0; }
        public function scroll-tree-to(i: int) {
            if (i * 24px < -tree-list.content-y || (i + 1) * 24px > -tree-list.content-y + tree-list.visible-height) {
                tree-list.content-y = -max(0px, i * 24px - tree-list.visible-height / 2);
            }
        }
        public function scroll-to-row(i: int) {
            if (root.view != 0) {
                // the list's index is a position in the grid: its row is index / cols
                if (i < root.nd) { return; }
                if (Math.floor((i - root.nd) / root.cols) * (root.view == 2 ? 132px : 70px) < -glist.content-y) { glist.content-y = -Math.floor((i - root.nd) / root.cols) * (root.view == 2 ? 132px : 70px); }
                else if ((Math.floor((i - root.nd) / root.cols) + 1) * (root.view == 2 ? 132px : 70px) > -glist.content-y + glist.visible-height) { glist.content-y = -((Math.floor((i - root.nd) / root.cols) + 1) * (root.view == 2 ? 132px : 70px) - glist.visible-height); }
                return;
            }
            if (i * 24px < -list.content-y) { list.content-y = -i * 24px; }
            else if ((i + 1) * 24px > -list.content-y + list.visible-height) { list.content-y = -((i + 1) * 24px - list.visible-height); }
        }
    }
}

struct TNode {
    path: String,
    name: String,
    depth: i32,
    expanded: bool,
    has_kids: bool,
    kind: i32,       // 0 folder, 1 drive, 2 This PC
    modified: u64,   // the folder's own Date Modified (seconds), 0 = unknown
    usage: String,   // "Used 211GB/463GB" for a drive
    letter: char,
}

#[derive(Default)]
struct State {
    cwd: String,
    items: Vec<listing::FileItem>,
    tree: Vec<TNode>,
    base_status: String,
    freq: frequent::Stats,
    freq_file: std::path::PathBuf,
    sort_col: i32,
    sort_desc: bool,
    sel: std::collections::HashSet<String>, // the selected paths (the focused row is the Slint `selected`)
    anchor: i32,
    clip: Option<(Vec<String>, bool)>, // paths, is a cut
    dlg: Option<Dlg>,
    next_job: u64,
    view: i32,
    grid_w: f32,
    vis: (i32, i32),
    pending: std::collections::HashSet<String>,
    below: std::collections::HashMap<String, u64>, // newest folder date anywhere below a folder (tree_newest)
}

/// What the open dialog is asking (its answer comes back through `dialog-choice`).
enum Dlg {
    Clash { paths: Vec<String>, dest: String, is_move: bool, clashes: Vec<paste::Clash>, at: usize, choices: HashMap<String, paste::Choice> },
    Delete(Vec<String>),
    Rename(String),
    NewFolder,
    Info,
}

thread_local! {
    static WEAK: RefCell<Option<slint::Weak<App>>> = RefCell::new(None);
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn short_size(n: u64) -> String {
    const GB: f64 = 1_073_741_824.0;
    let x = n as f64;
    if x >= 1024.0 * GB { format!("{:.1}TB", x / (1024.0 * GB)) }
    else if x >= 10.0 * GB { format!("{}GB", (x / GB).round()) }
    else if x >= GB { format!("{:.1}GB", x / GB) }
    else { format!("{}MB", (x / 1_048_576.0).round()) }
}

fn plain(path: String, name: String, depth: i32, kind: i32) -> TNode {
    TNode { path, name, depth, expanded: false, has_kids: false, kind, modified: 0, usage: String::new(), letter: ' ' }
}

fn drive_nodes() -> Vec<TNode> {
    let mut v = vec![TNode { has_kids: false, ..plain(String::new(), "This PC".into(), 0, 2) }];
    v.extend(drives::read_drives().into_iter().map(|d| {
        let label = if d.label.is_empty() { drives::default_name(&d.kind).to_string() } else { d.label.clone() };
        TNode {
            has_kids: d.ready,
            usage: if d.ready { format!("Used {}/{}", short_size(d.used), short_size(d.total)) } else { "not ready".into() },
            letter: d.letter.chars().next().unwrap_or('C'),
            ..plain(d.path, format!("{} ({}:)", label, d.letter), 0, 1)
        }
    }));
    v
}

fn child_folders(path: &str, depth: i32) -> Vec<TNode> {
    let Ok(rd) = std::fs::read_dir(path) else { return Vec::new() };
    let mut v: Vec<TNode> = rd
        .flatten()
        .filter_map(|e| {
            let m = e.metadata().ok().filter(|m| m.is_dir())?;
            let p = e.path().to_string_lossy().to_string();
            let modified = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
            Some(TNode { has_kids: listing::has_tree_children(&p), modified, ..plain(p, e.file_name().to_string_lossy().to_string(), depth, 0) })
        })
        .collect();
    v.sort_by(|a, b| listing::natural_cmp(&a.name, &b.name));
    ask_newest_below(v.iter().map(|n| n.path.clone()).collect());
    v
}

// ---- folder colours by date (fileAge.ts): today / within 30 days / older / over a year ----

/// 0 today, 1 recent, 2 old, 3 ancient; an unknown date is the usual yellow ("recent").
fn age_of(secs: u64) -> usize {
    if secs == 0 {
        return 1;
    }
    let now = now_ms() / 1000;
    if localtime::from_unix(secs).ymd() == localtime::today() {
        return 0;
    }
    let days = now.saturating_sub(secs) as f64 / 86_400.0;
    if days > 365.0 { 3 } else if days > 30.0 { 2 } else { 1 }
}

/// Local midnight today in unix seconds: the `since` of `tree_newest`.
fn start_of_today() -> i64 {
    let now = now_ms() / 1000;
    let t = localtime::from_unix(now);
    now as i64 - (t.hour * 3600 + t.minute * 60 + t.second) as i64
}

// (fill, stroke) per age, light then dark: the --tree-folder-<age>-* tokens of index.css
const FOLDER_COLORS: [[(&str, &str); 4]; 2] = [
    [("#fb923c", "#c2410c"), ("#fcd34d", "#b45309"), ("#f3e6b8", "#b8a066"), ("#d4d4d8", "#71717a")],
    [("#f97316", "#fdba74"), ("#f59e0b", "#fcd34d"), ("#8a6f2e", "#b59a55"), ("#52525b", "#a1a1aa")],
];

thread_local! {
    static ICONS: RefCell<std::collections::HashMap<(usize, usize), slint::Image>> = RefCell::new(Default::default());
}

fn folder_icon(age: usize, dark: usize) -> slint::Image {
    ICONS.with(|c| {
        c.borrow_mut()
            .entry((age, dark))
            .or_insert_with(|| {
                let (fill, stroke) = FOLDER_COLORS[dark][age];
                let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="{fill}" stroke="{stroke}" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round"><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/></svg>"#);
                slint::Image::load_from_svg_data(svg.as_bytes()).unwrap_or_default()
            })
            .clone()
    })
}

fn newest_of(own: u64, path: &str, s: &State) -> u64 {
    own.max(s.below.get(&frequent::key_of(path)).copied().unwrap_or(0))
}

/// Ask for the newest date below each folder on a worker thread (cached 120 s in core); the answer recolours the
/// tree and the list on the UI thread.
fn ask_newest_below(paths: Vec<String>) {
    if paths.is_empty() {
        return;
    }
    let since = start_of_today();
    let Some(weak) = WEAK.with(|w| w.borrow().clone()) else { return };
    std::thread::spawn(move || {
        let found: Vec<(String, u64)> =
            paths.iter().map(|p| (frequent::key_of(p), boonsh_core::tree_newest::newest_below_cached(p, since).max(0) as u64)).collect();
        let _ = weak.upgrade_in_event_loop(move |ui| {
            STATE.with(|s| s.borrow_mut().below.extend(found));
            push_tree(&ui);
            push_rows(&ui);
        });
    });
}

fn drive_color(letter: char) -> (slint::Color, slint::Color) {
    // --drive-0..7 of index.css, C: first; light shades then dark
    const LIGHT: [u32; 8] = [0x0369a1, 0xbe185d, 0x0f766e, 0xb91c1c, 0x4338ca, 0x4d7c0f, 0xa21caf, 0x0e7490];
    const DARK: [u32; 8] = [0x38bdf8, 0xf472b6, 0x2dd4bf, 0xf87171, 0x818cf8, 0xa3e635, 0xe879f9, 0x22d3ee];
    let i = (letter.to_ascii_uppercase() as i32 - 'C' as i32).rem_euclid(8) as usize;
    (slint::Color::from_argb_encoded(0xff00_0000 | LIGHT[i]), slint::Color::from_argb_encoded(0xff00_0000 | DARK[i]))
}

fn same_path(a: &str, b: &str) -> bool {
    a.trim_end_matches('\\').eq_ignore_ascii_case(b.trim_end_matches('\\'))
}

const FREQ_COUNT: usize = 3; // boonsh's default; its Settings choose 3..10

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn push_freq(ui: &App) {
    let rows: Vec<FreqRow> = STATE.with(|s| {
        let s = s.borrow();
        let here = frequent::key_of(&s.cwd);
        frequent::top_folders(&s.freq, FREQ_COUNT)
            .into_iter()
            .map(|e| FreqRow { name: frequent::folder_label(&e.path).into(), current: frequent::key_of(&e.path) == here, path: e.path.into() })
            .collect()
    });
    ui.set_freq(ModelRc::new(VecModel::from(rows)));
}

/// Count a folder the user went to (not a refresh) and save the stats.
fn note_visit(path: Option<&str>, forget: Option<&str>) {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        if let Some(p) = path {
            frequent::record_visit(&mut s.freq, p, now_ms());
        }
        if let Some(p) = forget {
            frequent::remove_visit(&mut s.freq, p);
        }
        frequent::save(&s.freq_file, &s.freq);
    });
}

fn push_tree(ui: &App) {
    let rows: Vec<TreeRow> = STATE.with(|s| {
        let s = s.borrow();
        // each folder shows the newest of its own date, what is known below it, and its shown children (carried up)
        let n = s.tree.len();
        let mut eff: Vec<u64> = s.tree.iter().map(|x| newest_of(x.modified, &x.path, &s)).collect();
        let mut parent = vec![usize::MAX; n];
        let mut last: Vec<usize> = Vec::new();
        for i in 0..n {
            let d = s.tree[i].depth as usize;
            last.truncate(d + 1);
            if d > 0 && last.len() >= d {
                parent[i] = last[d - 1];
            }
            if last.len() == d { last.push(i); } else { last[d] = i; }
        }
        for i in (0..n).rev() {
            if parent[i] != usize::MAX {
                eff[parent[i]] = eff[parent[i]].max(eff[i]);
            }
        }
        s.tree
            .iter()
            .enumerate()
            .map(|(i, n)| {
                let age = age_of(eff[i]);
                let (dl, dd) = if n.kind == 1 { drive_color(n.letter) } else { Default::default() };
                TreeRow {
                    name: n.name.clone().into(),
                    usage: n.usage.clone().into(),
                    depth: n.depth,
                    expanded: n.expanded,
                    has_kids: n.has_kids,
                    current: n.kind != 2 && same_path(&n.path, &s.cwd),
                    kind: n.kind,
                    icon_light: if n.kind == 0 { folder_icon(age, 0) } else { Default::default() },
                    icon_dark: if n.kind == 0 { folder_icon(age, 1) } else { Default::default() },
                    drive_light: dl,
                    drive_dark: dd,
                }
            })
            .collect()
    });
    let cur = rows.iter().position(|r| r.current);
    ui.set_tree(ModelRc::new(VecModel::from(rows)));
    if let Some(i) = cur {
        ui.invoke_scroll_tree_to(i as i32);
    }
}

fn toggle_node(ui: &App, i: usize) {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let Some(n) = s.tree.get(i) else { return };
        if !n.has_kids {
            return;
        }
        let depth = n.depth;
        if n.expanded {
            let end = s.tree[i + 1..].iter().position(|x| x.depth <= depth).map_or(s.tree.len(), |p| i + 1 + p);
            s.tree.drain(i + 1..end);
            s.tree[i].expanded = false;
        } else {
            let kids = child_folders(&s.tree[i].path.clone(), depth + 1);
            s.tree[i].has_kids = !kids.is_empty();
            s.tree[i].expanded = !kids.is_empty();
            s.tree.splice(i + 1..i + 1, kids);
        }
    });
    push_tree(ui);
}

/// Expand the tree down to `path` (if it is under a drive) so the open folder is visible.
fn reveal(path: &str) {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let mut at = 0;
        while at < s.tree.len() {
            let n = &s.tree[at];
            let inside = same_path(&n.path, path) || path.to_lowercase().starts_with(&format!("{}\\", n.path.trim_end_matches('\\').to_lowercase()));
            if !inside || same_path(&n.path, path) {
                if same_path(&n.path, path) {
                    break;
                }
                at += 1;
                continue;
            }
            if !n.expanded {
                let (depth, p) = (n.depth, n.path.clone());
                let kids = child_folders(&p, depth + 1);
                s.tree[at].expanded = !kids.is_empty();
                s.tree.splice(at + 1..at + 1, kids);
            }
            at += 1;
        }
    });
}

fn sort_items(items: &mut [listing::FileItem], col: i32, desc: bool) {
    items.sort_by(|a, b| {
        if a.is_dir != b.is_dir {
            return b.is_dir.cmp(&a.is_dir); // folders stay first
        }
        let o = match col {
            1 => a.size.cmp(&b.size),
            2 => a.modified_timestamp.cmp(&b.modified_timestamp),
            _ => listing::natural_cmp(&a.name, &b.name),
        }
        .then_with(|| listing::natural_cmp(&a.name, &b.name));
        if desc { o.reverse() } else { o }
    });
}

fn rows_of(items: &[listing::FileItem]) -> ModelRc<Row> {
    let rows: Vec<Row> = STATE.with(|s| {
        let s = s.borrow();
        items
            .iter()
            .map(|i| {
                let age = if i.is_dir { age_of(newest_of(i.modified_timestamp, &i.path, &s)) } else { 1 };
                let pic = if i.is_dir { None } else { PICS.with(|p| p.borrow().get(&icon_key(i)).cloned().flatten()) };
                Row {
                    has_pic: pic.is_some(),
                    pic: pic.unwrap_or_default(),
                    name: SharedString::from(i.name.as_str()),
                    size: if i.is_dir { "".into() } else { i.size_formatted.as_str().into() },
                    date: i.modified.as_str().into(),
                    is_dir: i.is_dir,
                    icon_light: if i.is_dir { folder_icon(age, 0) } else { Default::default() },
                    icon_dark: if i.is_dir { folder_icon(age, 1) } else { Default::default() },
                }
            })
            .collect()
    });
    ModelRc::new(VecModel::from(rows))
}

// ---- Tiles / Thumbnails: Windows icons and content thumbnails, loaded for the rows in view only ----

thread_local! {
    // key -> picture; None = Windows has none (do not ask again)
    static PICS: RefCell<std::collections::HashMap<String, Option<slint::Image>>> = RefCell::new(Default::default());
}

thread_local! {
    static TEXTS: RefCell<std::collections::HashMap<String, Option<String>>> = RefCell::new(Default::default());
}

fn text_key(i: &listing::FileItem) -> Option<String> {
    let e = i.ext.to_lowercase();
    (!i.is_dir && i.size > 0 && !THUMB_EXTS.contains(&e.as_str()) && !OWN_ICON_EXTS.contains(&e.as_str())).then(|| format!("tx|{}|{}", i.path, i.modified_timestamp))
}

/// The first ~2000 bytes as text, or None when the file looks binary (a NUL byte) or cannot be read.
fn read_text_prefix(path: &str) -> Option<String> {
    use std::io::Read;
    let mut buf = vec![0u8; 2000];
    let n = std::fs::File::open(path).ok()?.read(&mut buf).ok()?;
    buf.truncate(n);
    if buf.is_empty() || buf.contains(&0) { return None; }
    Some(String::from_utf8_lossy(&buf).replace("\r\n", "\n"))
}

const THUMB_EXTS: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "bmp", "ico", "tif", "tiff", "mp4", "mkv", "avi", "mov", "wmv", "webm", "m4v", "pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx"];
const OWN_ICON_EXTS: &[&str] = &["exe", "lnk", "ico", "url", "msi", "scr", "cur"];

fn icon_key(i: &listing::FileItem) -> String {
    let e = i.ext.to_lowercase();
    if OWN_ICON_EXTS.contains(&e.as_str()) { format!("ic|{}", i.path) } else { format!("ic|.{e}") }
}

fn thumb_key(i: &listing::FileItem) -> Option<String> {
    THUMB_EXTS.contains(&i.ext.to_lowercase().as_str()).then(|| format!("th|{}|{}", i.path, i.modified_timestamp))
}

fn cell_size(view: i32) -> (f32, f32) {
    if view == 2 { (137.0, 132.0) } else { (260.0, 70.0) }
}

fn cols_for(view: i32, width: f32) -> i32 {
    (((width - 12.0).max(0.0) / cell_size(view).0).floor() as i32).max(1)
}

fn type_label(i: &listing::FileItem) -> String {
    if i.is_dir { "File Folder".into() } else if i.ext.is_empty() { "File".into() } else { i.ext.to_uppercase() }
}

/// Draw the grid for Tiles / Thumbnails from the items in state (rows of `cols` cards).
fn push_grid(ui: &App) {
    STATE.with(|s| s.borrow_mut().grid_w = ui.get_grid_w());
    let (view, cols) = STATE.with(|s| { let s = s.borrow(); (s.view, cols_for(s.view, s.grid_w)) });
    ui.set_view(view);
    ui.set_cols(cols);
    if view == 0 {
        ui.set_grid(ModelRc::new(VecModel::from(Vec::<GridRow>::new())));
        ui.set_folder_chips(ModelRc::new(VecModel::from(Vec::<GridRow>::new())));
        request_pics();
        return;
    }
    let rows: Vec<GridRow> = STATE.with(|s| {
        let s = s.borrow();
        let cells: Vec<Cell> = s
            .items
            .iter()
            .enumerate()
            .map(|(n, i)| {
                let age = if i.is_dir { age_of(newest_of(i.modified_timestamp, &i.path, &s)) } else { 1 };
                let (pic, thumb) = PICS.with(|p| {
                    let p = p.borrow();
                    if i.is_dir { return (None, false) }
                    if let Some(Some(img)) = thumb_key(i).and_then(|k| p.get(&k)) { return (Some(img.clone()), true) }
                    (p.get(&icon_key(i)).cloned().flatten(), false)
                });
                let text = if i.is_dir { None } else { text_key(i).and_then(|k| TEXTS.with(|x| x.borrow().get(&k).cloned().flatten())) };
                Cell {
                    text: text.unwrap_or_default().into(),
                    index: n as i32,
                    name: i.name.as_str().into(),
                    detail: format!("{} • {}", type_label(i), if i.is_dir { "—" } else { i.size_formatted.as_str() }).into(),
                    date: i.modified.as_str().into(),
                    is_dir: i.is_dir,
                    thumb,
                    has_pic: pic.is_some(),
                    pic: pic.unwrap_or_default(),
                    icon_light: if i.is_dir { folder_icon(age, 0) } else { Default::default() },
                    icon_dark: if i.is_dir { folder_icon(age, 1) } else { Default::default() },
                }
            })
            .collect();
        let files: Vec<Cell> = if view == 2 { cells.iter().filter(|c| !c.is_dir).cloned().collect() } else { cells };
        files.chunks(cols as usize).map(|c| GridRow { cells: ModelRc::new(VecModel::from(c.to_vec())) }).collect()
    });
    ui.set_grid(ModelRc::new(VecModel::from(rows)));
    // Thumbnails view: folders sit in a strip of chips above the file cards, as boonsh does
    let (chips, nd) = STATE.with(|s| {
        let s = s.borrow();
        if view != 2 { return (Vec::new(), 0) }
        let ccols = (((s.grid_w - 12.0).max(0.0) / 186.0).floor() as usize).max(1);
        let dirs: Vec<Cell> = s.items.iter().enumerate().filter(|(_, i)| i.is_dir).map(|(n, i)| {
            let age = age_of(newest_of(i.modified_timestamp, &i.path, &s));
            Cell { index: n as i32, name: i.name.as_str().into(), detail: "".into(), date: "".into(), is_dir: true, thumb: false, has_pic: false, pic: Default::default(), text: "".into(), icon_light: folder_icon(age, 0), icon_dark: folder_icon(age, 1) }
        }).collect();
        let nd = dirs.len() as i32;
        (dirs.chunks(ccols).map(|c| GridRow { cells: ModelRc::new(VecModel::from(c.to_vec())) }).collect(), nd)
    });
    ui.set_nd(nd);
    ui.set_folder_chips(ModelRc::new(VecModel::from(chips)));
    request_pics();
}

/// Ask Windows (on a worker thread) for the pictures of the cards in view that are not known yet.
fn request_pics() {
    let Some(weak) = WEAK.with(|w| w.borrow().clone()) else { return };
    let jobs: Vec<(String, String, u8)> = STATE.with(|s| {
        let mut s = s.borrow_mut();
        let cols = if s.view == 0 { 1 } else { cols_for(s.view, s.grid_w) as usize };
        let all: Vec<listing::FileItem> = if s.view == 2 { s.items.iter().filter(|i| !i.is_dir).cloned().collect() } else { s.items.clone() };
        let (a, b) = (s.vis.0.max(0) as usize * cols, ((s.vis.1.max(0) as usize + 1) * cols).min(all.len()));
        let mut out = Vec::new();
        for i in all.get(a..b).unwrap_or(&[]).to_vec() {
            if i.is_dir {
                continue;
            }
            let mut want = vec![(icon_key(&i), 0u8)];
            if let (Some(k), true) = (thumb_key(&i), s.view != 0) { want.push((k, 1)); }
            if let (Some(k), true) = (text_key(&i), s.view == 2) { want.push((k, 2)); }
            for (k, th) in want {
                let known = PICS.with(|p| p.borrow().contains_key(&k)) || TEXTS.with(|x| x.borrow().contains_key(&k));
                if !known && s.pending.insert(k.clone()) {
                    out.push((k, i.path.clone(), th));
                }
            }
        }
        out
    });
    if jobs.is_empty() {
        return;
    }
    std::thread::spawn(move || {
        for chunk in jobs.chunks(6) {
            let got: Vec<(String, Option<(u32, u32, Vec<u8>)>, Option<String>)> = chunk
                .iter()
                .map(|(k, p, kind)| match kind {
                    0 => (k.clone(), boonsh_core::shell_image::icon(p, 48), None),
                    1 => (k.clone(), boonsh_core::shell_image::thumbnail(p, 128), None),
                    _ => (k.clone(), None, read_text_prefix(p)),
                })
                .collect();
            let _ = weak.upgrade_in_event_loop(move |ui| {
                for (k, img, text) in got {
                    STATE.with(|s| s.borrow_mut().pending.remove(&k));
                    if k.starts_with("tx|") {
                        TEXTS.with(|x| x.borrow_mut().insert(k, text));
                    } else {
                        PICS.with(|p| p.borrow_mut().insert(k, img.map(|(w, h, d)| slint::Image::from_rgba8(slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&d, w, h)))));
                    }
                }
                if STATE.with(|s| s.borrow().view) == 0 {
                    let items = STATE.with(|s| s.borrow().items.clone());
                    ui.set_rows(rows_of(&items));
                } else {
                    push_grid(&ui);
                }
            });
        }
    });
}

/// Rebuild the list rows from the items in state (new icon colours arrived).
fn push_rows(ui: &App) {
    let items = STATE.with(|s| s.borrow().items.clone());
    ui.set_rows(rows_of(&items));
    push_grid(ui);
}

/// The status line: the folder's counts, plus the selected item's name.
// ---- Cut / Copy / Paste / Delete (the paste engine is boonsh_core::paste, shared with the web app) ----

fn selected_path(ui: &App) -> Option<String> {
    STATE.with(|s| usize::try_from(ui.get_selected()).ok().and_then(|i| s.borrow().items.get(i).map(|x| x.path.clone())))
}

fn show_dialog(ui: &App, title: &str, text: &str, buttons: &[&str], check: &str, input: Option<&str>) {
    ui.set_dialog_title(title.into());
    ui.set_dialog_text(text.into());
    ui.set_dialog_buttons(ModelRc::new(VecModel::from(buttons.iter().map(|b| SharedString::from(*b)).collect::<Vec<_>>())));
    ui.set_dialog_check_text(check.into());
    ui.set_dialog_check(false);
    ui.set_dialog_input_on(input.is_some());
    ui.set_dialog_input(input.unwrap_or("").into());
    ui.set_dialog_open(true);
    if input.is_none() { ui.invoke_focus_keys(); }
}

fn ask_name(ui: &App, title: &str, text: &str, value: &str, dlg: Dlg) {
    STATE.with(|s| s.borrow_mut().dlg = Some(dlg));
    show_dialog(ui, title, text, &["OK", "Cancel"], "", Some(value));
}

fn rename_start(ui: &App) {
    let sel = selection_paths(ui);
    if let [p] = sel.as_slice() {
        let name = Path::new(p).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        ask_name(ui, "Rename", "New name:", &name, Dlg::Rename(p.clone()));
    }
}

fn new_folder_start(ui: &App) {
    ask_name(ui, "New folder", "Folder name:", "New folder", Dlg::NewFolder);
}

/// A name the user typed: no path parts, not empty, not a Windows-reserved character.
fn valid_name(n: &str) -> bool {
    let n = n.trim();
    !n.is_empty() && n != "." && n != ".." && !n.chars().any(|c| "\\/:*?\"<>|".contains(c)) && !n.ends_with('.')
}

fn item_menu(ui: &App, i: i32) {
    let items = if i >= 0 {
        let inside = STATE.with(|s| { let s = s.borrow(); s.items.get(i as usize).is_some_and(|x| s.sel.contains(&x.path)) });
        if !inside { select(ui, i); }
        let single = selection_paths(ui).len() == 1;
        let mut v = Vec::new();
        if single { v.push("Open"); }
        v.extend(["Cut", "Copy"]);
        if STATE.with(|s| s.borrow().clip.is_some()) { v.push("Paste"); }
        if single { v.push("Rename"); }
        v.extend(["Delete", "New folder"]);
        v
    } else {
        let mut v = vec!["New folder"];
        if STATE.with(|s| s.borrow().clip.is_some()) { v.push("Paste"); }
        v
    };
    ui.set_menu_items(ModelRc::new(VecModel::from(items.into_iter().map(SharedString::from).collect::<Vec<_>>())));
    ui.invoke_open_cmenu();
}

fn menu_pick(ui: &App, what: &str) {
    match what {
        "Open" => { let i = ui.get_selected(); open_row(ui, i); }
        "Cut" => copy_or_cut(ui, true),
        "Copy" => copy_or_cut(ui, false),
        "Paste" => start_paste(ui),
        "Rename" => rename_start(ui),
        "Delete" => delete_selected(ui),
        "New folder" => new_folder_start(ui),
        _ => {}
    }
}

fn open_row(ui: &App, i: i32) {
    let Some(item) = STATE.with(|s| usize::try_from(i).ok().and_then(|i| s.borrow().items.get(i).cloned())) else { return };
    if item.is_dir { navigate(ui, &item.path); } else { open_path(&item.path); }
}

fn info(ui: &App, title: &str, text: &str) {
    STATE.with(|s| s.borrow_mut().dlg = Some(Dlg::Info));
    show_dialog(ui, title, text, &["OK"], "", None);
}

fn copy_or_cut(ui: &App, cut: bool) {
    let paths = selection_paths(ui);
    if !paths.is_empty() {
        let n = paths.len();
        STATE.with(|s| s.borrow_mut().clip = Some((paths, cut)));
        ui.set_status_sel(format!("{} {n} item{}", if cut { "Cut:" } else { "Copied:" }, if n == 1 { "" } else { "s" }).into());
    }
}

fn start_paste(ui: &App) {
    let Some((paths, is_move)) = STATE.with(|s| s.borrow().clip.clone()) else { return };
    let dest = STATE.with(|s| s.borrow().cwd.clone());
    let clashes = paste::clashes(&paths.iter().map(std::path::PathBuf::from).collect::<Vec<_>>(), Path::new(&dest));
    if clashes.is_empty() {
        run_paste(ui, paths, dest, is_move, HashMap::new());
    } else {
        STATE.with(|s| s.borrow_mut().dlg = Some(Dlg::Clash { paths, dest, is_move, clashes, at: 0, choices: HashMap::new() }));
        ask_clash(ui);
    }
}

fn ask_clash(ui: &App) {
    let q = STATE.with(|s| match &s.borrow().dlg {
        Some(Dlg::Clash { clashes, at, .. }) => {
            let c = &clashes[*at];
            let what = if c.in_paste { "An earlier item of this paste has the same name" } else { "A file with this name is already in the folder" };
            Some((format!("\"{}\" ({} of {})", c.name, at + 1, clashes.len()), what.to_string(), clashes.len() - at - 1))
        }
        _ => None,
    });
    if let Some((title, text, rest)) = q {
        show_dialog(ui, &title, &text, &["Replace", "Keep Both", "Skip", "Cancel"], if rest > 0 { "Do this for the remaining" } else { "" }, None);
    }
}

fn run_paste(ui: &App, paths: Vec<String>, dest: String, is_move: bool, choices: HashMap<String, paste::Choice>) {
    let job = STATE.with(|s| { let mut s = s.borrow_mut(); s.next_job += 1; s.next_job });
    let weak = ui.as_weak();
    ui.set_status_sel("Starting…".into());
    std::thread::spawn(move || {
        let flags = paste::register_job(job);
        let w2 = weak.clone();
        let emit = move |p: paste::Progress| {
            let text = match p.phase {
                "queued" => format!("Waiting for {} other copy job(s)…", p.ahead),
                "copy" if p.total_bytes > 0 => format!("{} {}% — {}", if is_move { "Moving" } else { "Copying" }, p.done_bytes * 100 / p.total_bytes, p.current.rsplit('\\').next().unwrap_or("")),
                _ => String::new(),
            };
            if !text.is_empty() { let _ = w2.upgrade_in_event_loop(move |ui| ui.set_status_sel(text.into())); }
        };
        let items: Vec<paste::Item> = paths.iter().map(|p| paste::Item { src: p.into(), parts: None }).collect();
        let only_renames = is_move && items.iter().all(|i| paste::same_volume(&i.src, Path::new(&dest)));
        let res = paste::run_blocking(job, &flags, !only_renames, &emit, |ctx| paste::paste_blocking(items, Path::new(&dest), is_move, &choices, ctx));
        paste::unregister_job(job);
        let _ = weak.upgrade_in_event_loop(move |ui| {
            // a cut that did not finish keeps the unmoved items on the clipboard
            STATE.with(|s| {
                let mut s = s.borrow_mut();
                if is_move { s.clip = if res.errors.is_empty() && !res.cancelled { None } else { s.clip.take().map(|(p, c)| (p.into_iter().filter(|x| !res.moved.iter().any(|(f, _)| f == x)).collect(), c)) }; }
            });
            refresh(&ui);
            if let Some(first) = res.pasted.first() {
                let at = STATE.with(|s| s.borrow().items.iter().position(|i| same_path(&i.path, first)));
                if let Some(i) = at { select(&ui, i as i32); ui.invoke_scroll_to_row(i as i32); }
            }
            ui.set_status_sel(String::new().into());
            if !res.errors.is_empty() { info(&ui, "Some items could not be pasted", &res.errors.join("\n")); }
        });
    });
}

fn delete_selected(ui: &App) {
    let paths = selection_paths(ui);
    if paths.is_empty() { return; }
    let what = if paths.len() == 1 { format!("\"{}\"", Path::new(&paths[0]).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()) } else { format!("These {} items", paths.len()) };
    STATE.with(|s| s.borrow_mut().dlg = Some(Dlg::Delete(paths)));
    show_dialog(ui, "Move to the Recycle Bin?", &format!("{what} will be moved to the Recycle Bin."), &["Delete", "Cancel"], "", None);
}

fn dialog_choice(ui: &App, i: i32, check: bool) {
    ui.set_dialog_open(false);
    ui.invoke_focus_keys();
    let typed = ui.get_dialog_input().to_string();
    let dlg = STATE.with(|s| s.borrow_mut().dlg.take());
    match dlg {
        Some(Dlg::Rename(from)) if i == 0 => {
            let name = typed.trim().to_string();
            let to = Path::new(&from).with_file_name(&name);
            if !valid_name(&name) { return info(ui, "Could not rename", "That is not a valid name."); }
            if to != Path::new(&from) && to.exists() && !to.to_string_lossy().eq_ignore_ascii_case(&from) { return info(ui, "Could not rename", "A file with that name already exists."); }
            if let Err(e) = std::fs::rename(&from, &to) { return info(ui, "Could not rename", &e.to_string()); }
            refresh(ui);
            let to = to.to_string_lossy().to_string();
            if let Some(n) = STATE.with(|s| s.borrow().items.iter().position(|x| same_path(&x.path, &to))) { select(ui, n as i32); ui.invoke_scroll_to_row(n as i32); }
        }
        Some(Dlg::NewFolder) if i == 0 => {
            let name = typed.trim().to_string();
            if !valid_name(&name) { return info(ui, "Could not create the folder", "That is not a valid name."); }
            let to = Path::new(&STATE.with(|s| s.borrow().cwd.clone())).join(&name);
            if let Err(e) = std::fs::create_dir(&to) { return info(ui, "Could not create the folder", &e.to_string()); }
            refresh(ui);
            let to = to.to_string_lossy().to_string();
            if let Some(n) = STATE.with(|s| s.borrow().items.iter().position(|x| same_path(&x.path, &to))) { select(ui, n as i32); ui.invoke_scroll_to_row(n as i32); }
        }
        Some(Dlg::Delete(paths)) if i == 0 => {
            let sel = ui.get_selected();
            for p in &paths {
                if let Err(e) = trash::delete(p) { info(ui, "Could not delete", &e.to_string()); return; }
            }
            refresh(ui);
            let n = STATE.with(|s| s.borrow().items.len()) as i32;
            if n > 0 { select(ui, sel.min(n - 1)); }
        }
        Some(Dlg::Clash { paths, dest, is_move, clashes, at, mut choices }) => {
            let choice = match i { 0 => paste::Choice::Replace, 1 => paste::Choice::Keep, 2 => paste::Choice::Skip, _ => return };
            let upto = if check { clashes.len() } else { at + 1 };
            for c in &clashes[at..upto] { choices.insert(c.source.clone(), choice); }
            if upto >= clashes.len() {
                run_paste(ui, paths, dest, is_move, choices);
            } else {
                STATE.with(|s| s.borrow_mut().dlg = Some(Dlg::Clash { paths, dest, is_move, clashes, at: at + 1, choices }));
                ask_clash(ui);
            }
        }
        _ => {}
    }
}

fn update_status(ui: &App) {
    let sel = STATE.with(|s| {
        let s = s.borrow();
        let chosen: Vec<&listing::FileItem> = s.items.iter().filter(|i| s.sel.contains(&i.path)).collect();
        match chosen.as_slice() {
            [] => None,
            [i] => Some(if i.is_dir { format!("Selected: {}", i.name) } else { format!("Selected: {} ({})", i.name, i.size_formatted) }),
            many => Some(format!("Selected: {} items ({})", many.len(), listing::format_size(many.iter().filter(|i| !i.is_dir).map(|i| i.size).sum(), false))),
        }
    });
    ui.set_status(STATE.with(|s| s.borrow().base_status.clone()).into());
    ui.set_status_sel(sel.unwrap_or_default().into());
}

fn push_marks(ui: &App) {
    let marks: Vec<bool> = STATE.with(|s| { let s = s.borrow(); s.items.iter().map(|i| s.sel.contains(&i.path)).collect() });
    ui.set_marks(ModelRc::new(VecModel::from(marks)));
}

/// Focus row `i` and make it the only selected one.
fn select(ui: &App, i: i32) {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let p = usize::try_from(i).ok().and_then(|i| s.items.get(i).map(|x| x.path.clone()));
        s.sel = p.into_iter().collect();
        s.anchor = i;
    });
    ui.set_selected(i);
    push_marks(ui);
    update_status(ui);
}

/// Put a saved selection back after a re-list or re-sort (paths that vanished are dropped).
fn restore_sel(ui: &App, saved: std::collections::HashSet<String>) {
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let present: std::collections::HashSet<String> = s.items.iter().map(|i| i.path.clone()).collect();
        s.sel = saved.into_iter().filter(|p| present.contains(p)).collect();
    });
    push_marks(ui);
    update_status(ui);
}

fn select_click(ui: &App, i: i32, ctrl: bool, shift: bool) {
    if !(ctrl || shift) {
        return select(ui, i);
    }
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        let n = s.items.len() as i32;
        if i < 0 || i >= n { return; }
        if shift {
            let (a, b) = (s.anchor.clamp(0, n - 1).min(i), s.anchor.clamp(0, n - 1).max(i));
            let range: Vec<String> = s.items[a as usize..=b as usize].iter().map(|x| x.path.clone()).collect();
            if !ctrl { s.sel.clear(); }
            s.sel.extend(range);
        } else {
            let p = s.items[i as usize].path.clone();
            if !s.sel.remove(&p) { s.sel.insert(p); }
            s.anchor = i;
        }
    });
    ui.set_selected(i);
    push_marks(ui);
    update_status(ui);
}

/// The paths an action works on: the selected ones in list order, else the focused row.
fn selection_paths(ui: &App) -> Vec<String> {
    let v: Vec<String> = STATE.with(|s| { let s = s.borrow(); s.items.iter().filter(|i| s.sel.contains(&i.path)).map(|i| i.path.clone()).collect() });
    if v.is_empty() { selected_path(ui).into_iter().collect() } else { v }
}


/// The path as clickable parts: "C:\\", then each folder with its full path.
fn crumbs_of(path: &str) -> ModelRc<Crumb> {
    let mut v = Vec::new();
    let mut acc = String::new();
    for (i, part) in path.split('\\').filter(|p| !p.is_empty()).enumerate() {
        acc = if i == 0 { format!("{part}\\") } else { format!("{}\\{part}", acc.trim_end_matches('\\')) };
        v.push(Crumb { label: if i == 0 { format!("{part}\\").into() } else { part.into() }, path: acc.clone().into() });
    }
    ModelRc::new(VecModel::from(v))
}

fn show_folder(ui: &App, path: &str) -> bool {
    match listing::read_local_directory(path, &|_, _| None) {
        Ok(mut r) => {
            let (col, desc) = STATE.with(|s| {
                let s = s.borrow();
                (s.sort_col, s.sort_desc)
            });
            sort_items(&mut r.items, col, desc);
            ui.set_rows(rows_of(&r.items));
            let folder_paths: Vec<String> = r.items.iter().filter(|i| i.is_dir).map(|i| i.path.clone()).collect();
            ask_newest_below(folder_paths);
            ui.set_path(r.current_path.as_str().into());
            let base = format!("{} folders, {} files  |  Total Size: {}", r.total_folders, r.total_files, listing::format_size(r.total_size, false));
            let cwd = r.current_path.clone();
            let cwd_for_crumbs = cwd.clone();
            STATE.with(|s| {
                let mut s = s.borrow_mut();
                s.cwd = cwd;
                s.items = r.items;
                s.base_status = base;
            });
            ui.set_crumbs(crumbs_of(&cwd_for_crumbs));
            push_marks(ui);
            update_status(ui);
            push_grid(ui);
            true
        }
        Err(e) => {
            ui.set_status(e.into());
            false
        }
    }
}

fn navigate(ui: &App, path: &str) {
    if !show_folder(ui, path) {
        note_visit(None, Some(path)); // a folder that cannot be opened leaves the list, as in the web app
        push_freq(ui);
        return;
    }
    let shown = STATE.with(|s| s.borrow().cwd.clone());
    note_visit(Some(&shown), None);
    STATE.with(|s| { let mut s = s.borrow_mut(); s.vis = (0, 8); s.sel.clear(); });
    push_marks(ui);
    ui.invoke_reset_grid_scroll();
    request_pics();
    select(ui, -1);
    let cwd = STATE.with(|s| s.borrow().cwd.clone());
    reveal(&cwd);
    push_tree(ui);
    push_freq(ui);
    let weak = ui.as_weak();
    dir_watch::watch(Some(cwd), None, move |_| {
        let _ = weak.upgrade_in_event_loop(|ui| refresh(&ui));
    });
}

/// Re-list the open folder after a change on disk, keeping the selected name.
fn refresh(ui: &App) {
    let cwd = STATE.with(|s| s.borrow().cwd.clone());
    let keep = selected_name(ui);
    let saved = STATE.with(|s| s.borrow().sel.clone());
    if !show_folder(ui, &cwd) {
        return;
    }
    let idx = keep.and_then(|n| STATE.with(|s| s.borrow().items.iter().position(|i| i.name == n)));
    select(ui, idx.map_or(-1, |i| i as i32));
    restore_sel(ui, saved);
}

fn selected_name(ui: &App) -> Option<String> {
    let i = ui.get_selected();
    STATE.with(|s| s.borrow().items.get(usize::try_from(i).ok()?).map(|i| i.name.clone()))
}

/// Open a file with its default program. ShellExecuteW takes the path as one string, so names with `&` or quotes
/// are never parsed as a command line.
fn open_path(path: &str) {
    use windows::core::{w, HSTRING};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    unsafe {
        ShellExecuteW(None, w!("open"), &HSTRING::from(path), None, None, SW_SHOWNORMAL);
    }
}

/// The Quick Access chips. shortcut: boonsh keeps the user's own list in the web app's storage, which this window
/// cannot read yet, so it shows the defaults (Home, Desktop, Downloads, Documents, C:).
fn quick_access() -> Vec<Chip> {
    let home = std::env::var("USERPROFILE").unwrap_or_default();
    let mut v = Vec::new();
    for (label, sub) in [("Home", ""), ("Desktop", "Desktop"), ("Downloads", "Downloads"), ("Documents", "Documents")] {
        let p = if sub.is_empty() { home.clone() } else { format!("{home}\\{sub}") };
        if Path::new(&p).is_dir() {
            v.push(Chip { label: label.into(), path: p.into() });
        }
    }
    v.push(Chip { label: "Drive (C:)".into(), path: "C:\\".into() });
    v
}

fn main() {
    let ui = App::new().unwrap();
    WEAK.with(|w| *w.borrow_mut() = Some(ui.as_weak()));
    if std::env::args().any(|a| a == "--dark") {
        slint::ComponentHandle::global::<Pal>(&ui).set_dark(true);
    }
    let w = ui.as_weak();
    ui.on_item_menu(move |i| item_menu(&w.unwrap(), i));
    let w = ui.as_weak();
    ui.on_menu_pick(move |m| menu_pick(&w.unwrap(), m.as_str()));
    let w = ui.as_weak();
    ui.on_new_folder_click(move || new_folder_start(&w.unwrap()));
    let w = ui.as_weak();
    ui.on_rename_click(move || rename_start(&w.unwrap()));
    let w = ui.as_weak();
    ui.on_select_click(move |i, c, s| select_click(&w.unwrap(), i, c, s));
    let w = ui.as_weak();
    ui.on_select_all(move || {
        let ui = w.unwrap();
        STATE.with(|s| { let mut s = s.borrow_mut(); s.sel = s.items.iter().map(|i| i.path.clone()).collect(); });
        push_marks(&ui);
        update_status(&ui);
    });
    let w = ui.as_weak();
    ui.on_cut_click(move || copy_or_cut(&w.unwrap(), true));
    let w = ui.as_weak();
    ui.on_copy_click(move || copy_or_cut(&w.unwrap(), false));
    let w = ui.as_weak();
    ui.on_paste_click(move || start_paste(&w.unwrap()));
    let w = ui.as_weak();
    ui.on_delete_click(move || delete_selected(&w.unwrap()));
    let w = ui.as_weak();
    ui.on_dialog_choice(move |i, c| dialog_choice(&w.unwrap(), i, c));
    let w = ui.as_weak();
    ui.on_set_view(move |v| {
        STATE.with(|s| { let mut s = s.borrow_mut(); s.view = v; s.vis = (0, 8); });
        let ui = w.unwrap();
        ui.invoke_reset_grid_scroll();
        push_grid(&ui);
    });
    let w = ui.as_weak();
    ui.on_grid_width(move |_| push_grid(&w.unwrap())); // the window was resized: push_grid reads the new width
    ui.on_grid_scrolled(move |a, b| {
        STATE.with(|s| s.borrow_mut().vis = (a, b));
        request_pics();
    });
    let w = ui.as_weak();
    ui.on_freq_remove(move |p: SharedString| {
        let ui = w.unwrap();
        note_visit(None, Some(p.as_str()));
        push_freq(&ui);
    });
    let w = ui.as_weak();
    ui.on_refresh_click(move || refresh(&w.unwrap()));
    ui.set_chips(ModelRc::new(VecModel::from(quick_access())));
    let w = ui.as_weak();
    ui.on_chip_click(move |p: SharedString| navigate(&w.unwrap(), p.as_str()));
    let file = std::env::var("APPDATA").map(|a| Path::new(&a).join("boonsh").join("native-frequent.json")).unwrap_or_default();
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.tree = drive_nodes();
        s.freq = frequent::load(&file);
        s.freq_file = file;
    });
    let start = std::env::args().skip(1).find(|a| !a.starts_with("--")).unwrap_or_else(listing::default_start_dir);
    navigate(&ui, &start);

    let w = ui.as_weak();
    ui.on_navigate_to(move |p| {
        let ui = w.unwrap();
        navigate(&ui, p.trim().trim_matches('"'));
    });
    let w = ui.as_weak();
    ui.on_go_up(move || {
        let ui = w.unwrap();
        let cwd = STATE.with(|s| s.borrow().cwd.clone());
        if let Some(parent) = Path::new(&cwd).parent() {
            let from = Path::new(&cwd).file_name().map(|n| n.to_string_lossy().to_string());
            navigate(&ui, &parent.to_string_lossy());
            if let Some(from) = from {
                if let Some(i) = STATE.with(|s| s.borrow().items.iter().position(|x| x.name == from)) {
                    select(&ui, i as i32);
                    ui.invoke_scroll_to_row(i as i32);
                }
            }
        }
    });
    let w = ui.as_weak();
    ui.on_select_row(move |i| select(&w.unwrap(), i));
    let w = ui.as_weak();
    ui.on_open_row(move |i| {
        let ui = w.unwrap();
        let Some(item) = STATE.with(|s| usize::try_from(i).ok().and_then(|i| s.borrow().items.get(i).cloned())) else { return };
        if item.is_dir {
            navigate(&ui, &item.path);
        } else {
            open_path(&item.path);
        }
    });
    let w = ui.as_weak();
    ui.on_move_selection(move |d| {
        let ui = w.unwrap();
        let n = STATE.with(|s| s.borrow().items.len()) as i32;
        if n == 0 {
            return;
        }
        let next = (ui.get_selected() + d).clamp(0, n - 1);
        if ui.get_shift_down() { select_click(&ui, next, ui.get_ctrl_down(), true); } else { select(&ui, next); }
        ui.invoke_scroll_to_row(next);
    });
    let w = ui.as_weak();
    ui.on_tree_click(move |i| {
        let ui = w.unwrap();
        // shortcut: the This PC view is not built yet, so that row only sits there
        let Some(p) = STATE.with(|s| s.borrow().tree.get(i as usize).filter(|n| n.kind != 2).map(|n| n.path.clone())) else { return };
        navigate(&ui, &p);
    });
    let w = ui.as_weak();
    ui.on_tree_toggle(move |i| toggle_node(&w.unwrap(), i as usize));

    let w = ui.as_weak();
    ui.on_sort_by(move |c| {
        let ui = w.unwrap();
        let keep = selected_name(&ui);
        let saved = STATE.with(|s| s.borrow().sel.clone());
        let (col, desc) = STATE.with(|s| {
            let mut s = s.borrow_mut();
            if s.sort_col == c {
                s.sort_desc = !s.sort_desc;
            } else {
                s.sort_col = c;
                s.sort_desc = c == 2; // dates: newest first on the first click
            }
            (s.sort_col, s.sort_desc)
        });
        let idx = STATE.with(|s| {
            let mut s = s.borrow_mut();
            sort_items(&mut s.items, col, desc);
            keep.and_then(|n| s.items.iter().position(|i| i.name == n))
        });
        STATE.with(|s| ui.set_rows(rows_of(&s.borrow().items)));
        ui.set_sort_col(col);
        ui.set_sort_asc(!desc);
        select(&ui, idx.map_or(-1, |i| i as i32));
        restore_sel(&ui, saved);
    });

    ui.run().unwrap();
}
