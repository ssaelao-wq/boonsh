//! boonsh's native window (milestone 2 of the hybrid plan): a Slint window that calls boonsh-core directly, no
//! WebView. First slice: path bar, folder tree, file list (drawn only for the rows in view by Slint's ListView),
//! status bar, live refresh. Everything on screen is driven from the UI thread through `STATE`.

use boonsh_core::{dir_watch, drives, listing};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::path::Path;

slint::slint! {
    import { ListView, LineEdit, Button } from "std-widgets.slint";

    struct Row { name: string, size: string, date: string, is_dir: bool }
    struct TreeRow { name: string, depth: int, expanded: bool, has-kids: bool, current: bool }

    export component App inherits Window {
        title: "boonsh - " + root.path;
        width: 1100px; height: 720px;
        in property <[Row]> rows;
        in property <[TreeRow]> tree;
        in property <string> path;
        in property <string> status;
        in-out property <int> selected: -1;
        callback navigate-to(string);
        callback go-up();
        callback open-row(int);
        callback select-row(int);
        callback move-selection(int);
        callback tree-click(int);
        callback tree-toggle(int);

        VerticalLayout {
            // header: Up + path box
            Rectangle {
                height: 40px;
                HorizontalLayout {
                    padding: 6px; spacing: 6px;
                    Button { text: "↑"; width: 36px; clicked => { root.go-up(); } }
                    path-edit := LineEdit {
                        text: root.path;
                        accepted(t) => { root.navigate-to(t); }
                    }
                }
            }
            HorizontalLayout {
                // folder tree
                Rectangle {
                    width: 260px;
                    background: #f3f3f3;
                    tree-list := ListView {
                        for t[i] in root.tree : Rectangle {
                            height: 24px;
                            background: t.current ? #cfe3f7 : transparent;
                            Text { x: 6px + t.depth * 16px + 18px; text: t.name; vertical-alignment: center; height: parent.height; overflow: elide; width: parent.width - self.x - 4px; }
                            Text { x: 6px + t.depth * 16px; width: 16px; height: parent.height; text: !t.has-kids ? "" : t.expanded ? "v" : ">"; horizontal-alignment: center; vertical-alignment: center; color: #555; }
                            TouchArea { x: 0; width: 6px + t.depth * 16px + 16px; clicked => { root.tree-toggle(i); } }
                            TouchArea { x: 6px + t.depth * 16px + 16px; width: parent.width - self.x; clicked => { root.tree-click(i); } }
                        }
                    }
                }
                // file list
                VerticalLayout {
                    Rectangle {
                        height: 26px; background: #ececec;
                        HorizontalLayout {
                            spacing: 8px; padding-left: 8px; padding-right: 8px;
                            Text { text: "Name"; horizontal-stretch: 3; vertical-alignment: center; font-weight: 600; }
                            Text { text: "Size"; width: 90px; horizontal-alignment: right; vertical-alignment: center; font-weight: 600; }
                            Text { text: "Date modified"; width: 140px; vertical-alignment: center; font-weight: 600; }
                        }
                    }
                    list := ListView {
                        for r[i] in root.rows : Rectangle {
                            height: 24px;
                            background: i == root.selected ? #cfe3f7 : transparent;
                            HorizontalLayout {
                                spacing: 8px; padding-left: 8px; padding-right: 8px;
                                Text { text: (r.is_dir ? "📁 " : "") + r.name; horizontal-stretch: 3; overflow: elide; vertical-alignment: center; }
                                Text { text: r.size; width: 90px; horizontal-alignment: right; vertical-alignment: center; }
                                Text { text: r.date; width: 140px; vertical-alignment: center; }
                            }
                            TouchArea {
                                clicked => { keys.focus(); root.select-row(i); }
                                double-clicked => { root.open-row(i); }
                            }
                        }
                    }
                }
            }
            Rectangle {
                height: 24px; background: #ececec;
                Text { x: 8px; text: root.status; vertical-alignment: center; height: parent.height; }
            }
        }
        // keyboard: arrows, Enter, Backspace (works while the list has focus)
        keys := FocusScope {
            key-pressed(e) => {
                if (e.text == Key.UpArrow) { root.move-selection(-1); accept }
                else if (e.text == Key.DownArrow) { root.move-selection(1); accept }
                else if (e.text == Key.Return) { root.open-row(root.selected); accept }
                else if (e.text == Key.Backspace) { root.go-up(); accept }
                else { reject }
            }
        }
        public function scroll-tree-to(i: int) {
            if (i * 24px < -tree-list.content-y || (i + 1) * 24px > -tree-list.content-y + tree-list.visible-height) {
                tree-list.content-y = -max(0px, i * 24px - tree-list.visible-height / 2);
            }
        }
        public function scroll-to-row(i: int) {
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
}

#[derive(Default)]
struct State {
    cwd: String,
    items: Vec<listing::FileItem>,
    tree: Vec<TNode>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn drive_nodes() -> Vec<TNode> {
    drives::read_drives()
        .into_iter()
        .map(|d| {
            let label = if d.label.is_empty() { drives::default_name(&d.kind).to_string() } else { d.label.clone() };
            TNode { name: format!("{} ({}:)", label, d.letter), has_kids: d.ready, path: d.path, depth: 0, expanded: false }
        })
        .collect()
}

fn child_folders(path: &str, depth: i32) -> Vec<TNode> {
    let Ok(rd) = std::fs::read_dir(path) else { return Vec::new() };
    let mut v: Vec<TNode> = rd
        .flatten()
        .filter(|e| e.metadata().map(|m| m.is_dir()).unwrap_or(false))
        .map(|e| {
            let p = e.path().to_string_lossy().to_string();
            TNode { name: e.file_name().to_string_lossy().to_string(), has_kids: listing::has_tree_children(&p), path: p, depth, expanded: false }
        })
        .collect();
    v.sort_by(|a, b| listing::natural_cmp(&a.name, &b.name));
    v
}

fn same_path(a: &str, b: &str) -> bool {
    a.trim_end_matches('\\').eq_ignore_ascii_case(b.trim_end_matches('\\'))
}

fn push_tree(ui: &App) {
    let rows: Vec<TreeRow> = STATE.with(|s| {
        let s = s.borrow();
        s.tree
            .iter()
            .map(|n| TreeRow {
                name: n.name.clone().into(),
                depth: n.depth,
                expanded: n.expanded,
                has_kids: n.has_kids,
                current: same_path(&n.path, &s.cwd),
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

fn show_folder(ui: &App, path: &str) -> bool {
    match listing::read_local_directory(path, &|_, _| None) {
        Ok(r) => {
            let rows: Vec<Row> = r
                .items
                .iter()
                .map(|i| Row {
                    name: SharedString::from(i.name.as_str()),
                    size: if i.is_dir { "".into() } else { i.size_formatted.as_str().into() },
                    date: i.modified.as_str().into(),
                    is_dir: i.is_dir,
                })
                .collect();
            ui.set_rows(ModelRc::new(VecModel::from(rows)));
            ui.set_path(r.current_path.as_str().into());
            ui.set_status(
                format!("{} folders, {} files — {}", r.total_folders, r.total_files, listing::format_size(r.total_size, false)).into(),
            );
            let cwd = r.current_path.clone();
            STATE.with(|s| {
                let mut s = s.borrow_mut();
                s.cwd = cwd;
                s.items = r.items;
            });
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
        return;
    }
    ui.set_selected(-1);
    let cwd = STATE.with(|s| s.borrow().cwd.clone());
    reveal(&cwd);
    push_tree(ui);
    let weak = ui.as_weak();
    dir_watch::watch(Some(cwd), None, move |_| {
        let _ = weak.upgrade_in_event_loop(|ui| refresh(&ui));
    });
}

/// Re-list the open folder after a change on disk, keeping the selected name.
fn refresh(ui: &App) {
    let cwd = STATE.with(|s| s.borrow().cwd.clone());
    let keep = selected_name(ui);
    if !show_folder(ui, &cwd) {
        return;
    }
    let idx = keep.and_then(|n| STATE.with(|s| s.borrow().items.iter().position(|i| i.name == n)));
    ui.set_selected(idx.map_or(-1, |i| i as i32));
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

fn main() {
    let ui = App::new().unwrap();
    STATE.with(|s| s.borrow_mut().tree = drive_nodes());
    let start = std::env::args().nth(1).unwrap_or_else(listing::default_start_dir);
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
                    ui.set_selected(i as i32);
                    ui.invoke_scroll_to_row(i as i32);
                }
            }
        }
    });
    let w = ui.as_weak();
    ui.on_select_row(move |i| w.unwrap().set_selected(i));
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
        ui.set_selected(next);
        ui.invoke_scroll_to_row(next);
    });
    let w = ui.as_weak();
    ui.on_tree_click(move |i| {
        let ui = w.unwrap();
        let Some(p) = STATE.with(|s| s.borrow().tree.get(i as usize).map(|n| n.path.clone())) else { return };
        navigate(&ui, &p);
    });
    let w = ui.as_weak();
    ui.on_tree_toggle(move |i| toggle_node(&w.unwrap(), i as usize));

    ui.run().unwrap();
}
