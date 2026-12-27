import React, { useState, useEffect, useLayoutEffect, useMemo, useRef } from 'react';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { marked, Renderer } from 'marked';
import { OpenWithApp, loadOpenWith, saveOpenWith, topApps, recordUse, removeApp, extOf } from '../openWith';
import {
  AppWindow,
  FolderSearch,
  Folder,
  FileCode,
  FileImage,
  FileText,
  File as FileIcon,
  ArrowUp,
  ArrowDown,
  BookmarkPlus,
  ChevronRight,
  FolderPlus,
  FilePlus,
  Link,
  Edit3,
  Trash2,
  RefreshCw,
  ExternalLink,
  Plus,
  Scissors,
  Copy,
  ClipboardPaste,
  FileArchive,
  PackageOpen,
  Terminal,
  Check,
  Layers,
  ChevronDown,
  ShoppingBasket,
  LogOut,
  LogIn,
  FolderOpen,
  Unlink,
  ArrowRightLeft,
  Globe,
  Smartphone,
  QrCode,
} from 'lucide-react';
import { isBasket, shownName } from '../basket';
import { isGDrivePath, gdriveOpenInBrowser, getCachedGDriveFolderName, useGDriveThumbnails } from '../gdrive';
import { isLanPath, shareFilesToLan, openLanIncomingFolder, getLanStatus, LanStatus } from '../lan';
import { LanPanelEmptyView } from './LanPanelEmptyView';
import { useFileIcons, useThumbnails, useAppIcons, useTextPreviews } from '../fileIcons';
import { AppChooserDialog } from './AppChooserDialog';
import { isVideoExt } from '../video';
import { fileAge, isToday, startOfToday } from '../fileAge';
import { FileItem, ViewMode, SortOrder, ItemDetails } from '../types';
import { BUCKETS, BUCKET_LABEL, BUCKET_EXAMPLE, GroupSpec, Bucket, Row, formatBytes, itemsInGroup, toggleBucket } from '../grouping';
import {
  COLUMNS,
  ColumnId,
  ColumnPrefs,
  DateColumn,
  DateMode,
  SortLevel,
  cellText,
  detailKey,
  isDateColumn,
  visibleColumns,
} from '../columns';
import { useWindowed, WINDOW_MIN } from "../useWindowed";
import { useMenuPosition } from '../useMenuPosition';
import { PathVars, PathVarName, summarizeValue } from '../pathVars';
import { GlobalVarDef } from '../globalVars';

interface MainFilePanelProps {
  items: FileItem[];
  selectedPaths: Set<string>;
  onItemClick: (item: FileItem, mods: { ctrlKey: boolean; shiftKey: boolean }) => void;
  onItemContextSelect: (item: FileItem) => void;
  cutPaths: string[];
  selectionCount: number;
  canPaste: boolean;
  onCut: () => void;
  onCopy: () => void;
  onPaste: (into?: string) => void;
  onDeleteSelection: () => void;
  onClearSelection: () => void;
  onBulkRename: () => void;
  renameTrigger: number;
  menuRequest: { path: string; x: number; y: number } | null; // open the item menu (folder tree)
  onMenuRequestDone: () => void;
  /** two-pane mode: false for the pane that is not active (F2 must not open Rename there) */
  active?: boolean;
  zipSelectionCount: number;
  isBusy: boolean;
  onCompress: () => void;
  onExtract: () => void;
  onOpenDirectory: (path: string) => void;
  onOpenFile: (file: FileItem) => void;
  viewMode: ViewMode;
  colPrefs: ColumnPrefs;
  sortLevels: SortLevel[];
  details: Record<string, ItemDetails>;
  appByExt: Record<string, string>;
  rows: Row[]; // what the Details view draws: group headers and files
  groups: GroupSpec[];
  onGroupColumn: (column: ColumnId, buckets: Bucket[]) => void;
  onUngroupColumn: (column: ColumnId) => void;
  onUngroupAll: () => void;
  onToggleGroup: (id: string) => void;
  onSelectGroup: (items: FileItem[]) => void;
  onCollapseAll: () => void;
  onExpandAll: () => void;
  onSortClick: (column: ColumnId, additive: boolean) => void;
  onSortSet: (column: ColumnId, order: SortOrder, mode: 'only' | 'then') => void;
  onSortRemove: (column: ColumnId) => void;
  onDateMode: (column: DateColumn, kind: 'dateSort' | 'dateShow', mode: DateMode) => void;
  onHideColumn: (column: ColumnId) => void;
  onOpenColumnSettings: () => void;
  onAddQuickAccess?: (item: { label: string; path: string; icon_type?: string }) => void;
  currentPath?: string;
  onRefresh?: () => void;
  globalVars: GlobalVarDef[];
  pathVars: PathVars;
  onAssignPathVar: (name: PathVarName, paths: string[]) => void;
  // Baskets (basket.rs). basketMode: a basket is open (atTop = its top level, where Relink is offered)
  basketMode: { atTop: boolean } | null;
  // a file drag starts here (fromBasket: out of the open basket, so a drop on a pane copies only its linked parts)
  onFileDragStart?: (paths: string[], fromBasket: boolean) => void;
  // A Google Drive row's hand-tracked drag (see startGDriveDrag): the point under the pointer, for the hover
  // outline, then the point it was released at, for App to find the drop target the same way a real drop does.
  onGDriveDragOver?: (clientX: number, clientY: number) => void;
  onGDriveDrop?: (paths: string[], clientX: number, clientY: number, shift: boolean) => void;
  onCreateNew: (kind: 'folder' | 'file') => void;
  onCreateBasket: () => void;
  onPasteIntoBasket: (basket: string) => void;
  onRenamed: (from: string, to: string) => void;
  onOpenLocation: (item: FileItem) => void;
  onBasketDeleteFiles: () => void;
  onBasketLink: (items: FileItem[]) => void;
  onBasketClear: (items: FileItem[]) => void;
  onBasketRelink: (item: FileItem) => void;
  onCopyToOtherPane?: () => void;
  onMoveToOtherPane?: () => void;
  otherPaneTitle?: string;
}


// Document types Windows commonly has a thumbnail handler for (the first page/sheet/slide), asked for in the
// Thumbnails view the same way a video frame is; a type with no handler just falls back to its icon.
const DOC_THUMB_EXTS = new Set(['pdf', 'doc', 'docx', 'xls', 'xlsx', 'ppt', 'pptx']);
const IMAGE_THUMB_EXTS = new Set(['png', 'jpg', 'jpeg', 'webp', 'gif', 'bmp', 'svg', 'ico']);
const MARKDOWN_THUMB_EXTS = new Set(['md', 'markdown']);
// Types that already get a meaningful picture elsewhere (image/video/document) or their own distinct Windows
// icon (a program, a shortcut, ...), so a text-content preview would be redundant or misleading.
const TEXT_THUMB_SKIP_EXTS = new Set([
  ...IMAGE_THUMB_EXTS,
  ...DOC_THUMB_EXTS,
  'exe', 'lnk', 'cur', 'ani', 'url', 'website', 'msc', 'cpl', 'scr', 'appref-ms',
]);
// Whether `item` should try a text-content preview in the Thumbnails view, the same way the Preview panel
// tries `read_text_file` on anything that isn't an image or video: the backend's own NUL-byte check (see
// `read_text_previews`) is what actually decides binary vs. text, this just skips types with a better picture.
const wantsTextThumb = (item: FileItem) =>
  !item.is_dir && !item.state && !isBasket(item) && !isVideoExt(item.ext) && !TEXT_THUMB_SKIP_EXTS.has(item.ext.toLowerCase());

/** A tiny rendered-markdown preview for a Thumbnails-view card: like the Preview panel's own renderer, but with
 * images skipped (not worth another round trip for a picture this small). */
const markdownThumbHtml = (text: string): string => {
  try {
    const renderer = new Renderer();
    renderer.image = () => '';
    return marked.parse(text, { renderer, gfm: true, async: false }) as string;
  } catch {
    return '';
  }
};

const ImageThumbnail: React.FC<{
  path: string;
  name: string;
  fallbackIcon: React.ReactNode;
}> = ({ path, name, fallbackIcon }) => {
  const [imgSrc, setImgSrc] = useState<string>(() => {
    try {
      return convertFileSrc(path);
    } catch {
      return '';
    }
  });
  const [loadState, setLoadState] = useState<'initial' | 'fallback' | 'failed'>('initial');

  useEffect(() => {
    try {
      setImgSrc(convertFileSrc(path));
      setLoadState('initial');
    } catch {
      setImgSrc('');
      setLoadState('initial');
    }
  }, [path]);

  const handleError = () => {
    if (loadState === 'initial') {
      setLoadState('fallback');
      invoke<string>('read_image_base64', { path })
        .then((b64) => setImgSrc(b64))
        .catch(() => setLoadState('failed'));
    } else {
      setLoadState('failed');
    }
  };

  if (loadState === 'failed' || !imgSrc) {
    return <div className="grid-thumb-fallback">{fallbackIcon}</div>;
  }

  return (
    <img
      src={imgSrc}
      alt={name}
      className="grid-thumb-img"
      loading="lazy"
      onError={handleError}
    />
  );
};

export const MainFilePanel: React.FC<MainFilePanelProps> = ({
  items,
  selectedPaths,
  onItemClick,
  onItemContextSelect,
  cutPaths,
  selectionCount,
  canPaste,
  onCut,
  onCopy,
  onPaste,
  onDeleteSelection,
  onClearSelection,
  onBulkRename,
  renameTrigger,
  menuRequest,
  onMenuRequestDone,
  active = true,
  zipSelectionCount,
  isBusy,
  onCompress,
  onExtract,
  onOpenDirectory,
  onOpenFile,
  viewMode,
  colPrefs,
  sortLevels,
  details,
  appByExt,
  rows,
  groups,
  onGroupColumn,
  onUngroupColumn,
  onUngroupAll,
  onToggleGroup,
  onSelectGroup,
  onCollapseAll,
  onExpandAll,
  onSortClick,
  onSortSet,
  onSortRemove,
  onDateMode,
  onHideColumn,
  onOpenColumnSettings,
  onAddQuickAccess,
  currentPath = '',
  onRefresh,
  globalVars,
  pathVars,
  onAssignPathVar,
  basketMode,
  onFileDragStart,
  onGDriveDragOver,
  onGDriveDrop,
  onCreateNew,
  onCreateBasket,
  onPasteIntoBasket,
  onRenamed,
  onOpenLocation,
  onBasketDeleteFiles,
  onBasketLink,
  onBasketClear,
  onBasketRelink,
  onCopyToOtherPane,
  onMoveToOtherPane,
  otherPaneTitle,
}) => {
  const [contextMenu, setContextMenu] = useState<{
    x: number;
    y: number;
    item: FileItem | null;
  } | null>(null);

  const menuPos = useMenuPosition(contextMenu);

  useEffect(() => {
    if (!menuRequest) return;
    const item = items.find((i) => i.path.toLowerCase() === menuRequest.path.toLowerCase());
    if (item) setContextMenu({ x: menuRequest.x, y: menuRequest.y, item });
    onMenuRequestDone();
  }, [menuRequest]);

  const [showNewSubmenu, setShowNewSubmenu] = useState<boolean>(false);
  const [showVarSubmenu, setShowVarSubmenu] = useState<boolean>(false);
  const [showOpenWith, setShowOpenWith] = useState<boolean>(false);
  const [chooserItem, setChooserItem] = useState<FileItem | null>(null); // "Choose App..." pop-up
  // Programs Windows lists for the right-clicked file's type (recommended + other), fetched once when "Open
  // with" is hovered; the same list backs its Recommended section and the "Choose App..." pop-up, so there is
  // only one `list_app_handlers` call per item.
  const [openWithHandlers, setOpenWithHandlers] = useState<{ item: FileItem; apps: { path: string; name: string; recommended: boolean }[] | null } | null>(null);
  const [openWithApps, setOpenWithApps] = useState<OpenWithApp[]>(loadOpenWith);
  useEffect(() => {
    setShowVarSubmenu(false);
    setShowOpenWith(false);
  }, [contextMenu]);
  // The item context menu has no overlay (see its render below), so the mouse can keep moving the hover
  // highlight and right-click a different row while it's open, like File Explorer. This closes it on a
  // click/right-click anywhere else; a click inside the menu is left to that item's own handler, and a
  // right-click on another row or the background opens a new one in its place (their own onContextMenu).
  useEffect(() => {
    if (!contextMenu) return;
    const closeMenuOnOutsideMouseDown = (e: MouseEvent) => {
      const menuEl = menuPos.ref.current;
      if (menuEl && menuEl.contains(e.target as Node)) return;
      setContextMenu(null);
      setShowNewSubmenu(false);
    };
    window.addEventListener('mousedown', closeMenuOnOutsideMouseDown);
    return () => window.removeEventListener('mousedown', closeMenuOnOutsideMouseDown);
  }, [contextMenu, menuPos.ref]);
  // The submenu opens level with its row; near the bottom of the window, slide it up so it stays visible
  const varSubmenuRef = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const el = varSubmenuRef.current;
    if (!showVarSubmenu || !el) return;
    el.style.top = '-4px';
    const over = el.getBoundingClientRect().bottom - (window.innerHeight - 4);
    if (over > 0) el.style.top = `${-4 - over}px`;
  }, [showVarSubmenu, globalVars.length]);
  const [showRenameModal, setShowRenameModal] = useState<{ item: FileItem; newName: string } | null>(null);
  const [showShortcutModal, setShowShortcutModal] = useState<{ name: string; targetPath: string } | null>(null);
  const [showLanQr, setShowLanQr] = useState<boolean>(false);
  const [lanStatus, setLanStatus] = useState<LanStatus | null>(null);

  useEffect(() => {
    if (isLanPath(currentPath)) {
      getLanStatus()
        .then((st) => {
          setLanStatus(st);
          const hasPaired =
            (st.paired_devices && st.paired_devices.length > 0) || st.is_client_connected;
          // First time connection (no paired device): show QR code
          // Next time (permanent flag set): auto-display the file list
          setShowLanQr(!hasPaired);
        })
        .catch(() => {});
    }
  }, [currentPath]);

  useEffect(() => {
    if (!isLanPath(currentPath)) return;
    const interval = setInterval(() => {
      getLanStatus().then(setLanStatus).catch(() => {});
    }, 2500);
    return () => clearInterval(interval);
  }, [currentPath]);

  // Column width state for resizable table columns
  const [colWidths, setColWidths] = useState<Record<ColumnId, number>>(
    () => Object.fromEntries(COLUMNS.map((c) => [c.id, c.width])) as Record<ColumnId, number>
  );

  const [resizing, setResizing] = useState<{
    col: ColumnId;
    startX: number;
    startWidth: number;
  } | null>(null);

  const handleResizeStart = (e: React.MouseEvent, col: ColumnId) => {
    e.preventDefault();
    e.stopPropagation();
    setResizing({
      col,
      startX: e.clientX,
      startWidth: colWidths[col],
    });
  };

  React.useEffect(() => {
    if (!resizing) return;

    const handleMouseMove = (e: MouseEvent) => {
      const deltaX = e.clientX - resizing.startX;
      const newWidth = Math.max(60, resizing.startWidth + deltaX);
      setColWidths((prev) => ({
        ...prev,
        [resizing.col]: newWidth,
      }));
    };

    const handleMouseUp = () => {
      setResizing(null);
    };

    window.addEventListener('mousemove', handleMouseMove);
    window.addEventListener('mouseup', handleMouseUp);
    return () => {
      window.removeEventListener('mousemove', handleMouseMove);
      window.removeEventListener('mouseup', handleMouseUp);
    };
  }, [resizing]);

  // Long folders draw only what is in view (useWindowed); the icon / thumbnail lookups below then also ask
  // only for those items, which is most of the saving in Thumbnails view (a text peek per file).
  const thumbFiles = useMemo(() => items.filter((i) => !i.is_dir), [items]);
  const hasGroupRows = useMemo(() => rows.some((r) => r.kind === 'group'), [rows]);
  const winCount = viewMode === 'details' ? rows.length : viewMode === 'tiles' ? items.length : thumbFiles.length;
  const winOn = winCount > WINDOW_MIN && !(viewMode === 'details' && hasGroupRows);
  const win = useWindowed(winCount, winOn, viewMode);
  const { first: winFirst, last: winLast } = win.range;
  const shownItems = useMemo(() => {
    if (!winOn) return items;
    if (viewMode === 'details') return rows.slice(winFirst, winLast).flatMap((r) => (r.kind === 'item' ? [r.item] : []));
    if (viewMode === 'tiles') return items.slice(winFirst, winLast);
    return [...items.filter((i) => i.is_dir), ...thumbFiles.slice(winFirst, winLast)];
  }, [winOn, viewMode, items, rows, thumbFiles, winFirst, winLast]);

  // the icon Windows shows for each file (the program that opens it), at the size this view draws icons
  const windowsIcon = useFileIcons(shownItems, viewMode === 'thumbnails' ? 36 : viewMode === 'tiles' ? 28 : 16, colPrefs.windowsIcons);
  // a frame of each movie in the Thumbnails/Tiles view (Explorer's thumbnail), instead of the player's icon
  const videoThumb = useThumbnails(shownItems, (i) => !i.is_dir && isVideoExt(i.ext), 128, viewMode === 'thumbnails' || viewMode === 'tiles');
  // Windows' own thumbnail (the first page/sheet/slide) for common documents in the Thumbnails view, the same
  // picture Explorer shows for these — only asked for in Thumbnails view, where there is room for it to matter
  const docThumb = useThumbnails(
    shownItems,
    (i) => !i.is_dir && DOC_THUMB_EXTS.has(i.ext.toLowerCase()),
    128,
    viewMode === 'thumbnails'
  );
  // Google Drive's own content thumbnail (images, video, PDF, Docs/Sheets/Slides, Word, Excel, ...) in the
  // Thumbnails view, since those files have no local path for the Windows APIs above to draw a picture from
  const gdriveThumb = useGDriveThumbnails(shownItems, viewMode === 'thumbnails' && isGDrivePath(currentPath));
  // A peek at a text file's own content in the Thumbnails view (the same idea as a video frame, for the many
  // types Windows has no thumbnail handler for), the same as the Preview panel's own "try it as text" fallback
  const textPreview = useTextPreviews(shownItems, wantsTextThumb, viewMode === 'thumbnails');

  // whether this plain file or folder was modified today (not a basket, not a gone/new basket item: those
  // already carry their own colour, which stays untouched)
  const plainItem = (item: FileItem) => !item.state && !isBasket(item);
  // the newest Date Modified anywhere below each folder shown (`tree_newest`, the same answer and cache the folder
  // tree uses), so a folder gets exactly its tree row's colour (all four: orange / yellow / dim yellow / grey)
  const [newestBelow, setNewestBelow] = useState<Record<string, number>>({});
  useEffect(() => {
    // only the folders in view (a folder with thousands of sub-folders must not walk them all); answers
    // for folders scrolled out of view are kept, and the backend caches them for 120 s anyway
    const folders = shownItems.filter((i) => i.is_dir && plainItem(i) && !isToday(i.modified_timestamp)).map((i) => i.path);
    if (folders.length === 0) return;
    let stale = false;
    invoke<number[]>('tree_newest', { paths: folders, since: startOfToday() })
      .then((res) => {
        if (!stale) setNewestBelow((prev) => ({ ...prev, ...Object.fromEntries(folders.map((p, i) => [p, res[i]])) }));
      })
      .catch(() => {});
    return () => {
      stale = true;
    };
  }, [shownItems]);
  // a folder's colour: its own date or the newest below it, whichever is newer (FolderTree's rule)
  const folderAgeOf = (item: FileItem) =>
    fileAge(Math.max(item.modified_timestamp ?? 0, newestBelow[item.path] ?? 0) || undefined);
  const modifiedToday = (item: FileItem) =>
    plainItem(item) && (item.is_dir ? folderAgeOf(item) === 'today' : isToday(item.modified_timestamp));
  // a real Windows icon (a drawn bitmap) cannot be recoloured; a file shown with one is marked orange on its
  // name instead (see the "name" column / tile-name / grid-card-name below), the same way the tree can't
  // recolour a drive's icon and marks it some other way
  const orangeIconUnavailable = (item: FileItem) => !item.is_dir && !!windowsIcon(item);
  const nameIsOrange = (item: FileItem) => modifiedToday(item) && orangeIconUnavailable(item);

  const getFileIcon = (item: FileItem, size = 16) => {
    const url = windowsIcon(item);
    if (url) return <img className="file-icon-img" src={url} width={size} height={size} alt="" draggable={false} />;
    // hairline: one physical screen pixel at every icon size (lucide's default is a thick line that grows with the
    // icon). At 175% Windows scaling that is 0.57 CSS px; on a 100% screen it stays 1 px.
    const thin = { size, strokeWidth: 1 / Math.max(1, window.devicePixelRatio || 1), absoluteStrokeWidth: true };
    // inside a basket: gone (nothing at the linked path) / new (not linked yet): grey, with an out / in arrow
    if (item.state === 'gone') return <LogOut {...thin} style={{ color: 'var(--text-dim)' }} />;
    if (item.state === 'new') return <LogIn {...thin} style={{ color: 'var(--text-dim)' }} />;
    if (isBasket(item)) return <ShoppingBasket {...thin} style={{ color: 'var(--basket-color)' }} />;
    const today = modifiedToday(item);
    // filled folders so they stand out from the files (shades per theme in index.css), coloured by date exactly
    // like the folder tree: orange today, yellow within 30 days, dim yellow older, grey over a year
    if (item.is_dir) {
      const age = folderAgeOf(item);
      return <Folder {...thin} style={{ color: `var(--tree-folder-${age}-stroke)`, fill: `var(--tree-folder-${age}-fill)` }} />;
    }
    // a file with no real Windows icon (an unknown type, or the setting is off): its own lucide icon can be
    // coloured orange too, same as a folder
    const color = today ? 'var(--tree-folder-today-stroke)' : 'var(--text-muted)';
    const ext = item.ext.toLowerCase();
    if (ext === 'gdoc' || ext === 'gsheet' || ext === 'gslides') {
      return <FileText {...thin} style={{ color: '#38bdf8' }} />;
    }
    if (['png', 'jpg', 'jpeg', 'webp', 'gif', 'bmp', 'svg', 'ico'].includes(ext)) {
      return <FileImage {...thin} style={{ color }} />;
    }
    if (['rs', 'js', 'ts', 'tsx', 'py', 'ps1', 'json', 'toml', 'yaml', 'html', 'css'].includes(ext)) {
      return <FileCode {...thin} style={{ color }} />;
    }
    if (['md', 'txt', 'log', 'doc', 'pdf'].includes(ext)) {
      return <FileText {...thin} style={{ color }} />;
    }
    return <FileIcon {...thin} style={{ color: today ? color : 'var(--text-dim)' }} />;
  };

  const cutSet = new Set(cutPaths);
  // extra row classes: grey gone / new basket items, a basket that is a drop target
  const rowExtra = (item: FileItem) =>
    `${item.state ? `basket-${item.state}` : ''}`;

  // Clicking empty space (not an item) clears the selection, like Explorer
  const handleBackgroundClick = (e: React.MouseEvent) => {
    if (e.target === e.currentTarget) onClearSelection();
  };

  // Dragging a selected item drags every selected item, as real Windows files (file_drag.rs), so other programs
  // take them too (a movie dropped on VLC plays). The page's HTML drag is cancelled: it carries no files, and
  // Tauri's window drop handler would swallow it. Drops on boonsh itself arrive through Tauri's drag-drop event
  // (App's `onDragDropEvent`), like drops from Explorer.
  const startFileDrag = (item: FileItem) => {
    if (item.state) return; // a gone / new basket entry: nothing (or nothing linked) to drag
    const paths = selectedPaths.has(item.path)
      ? items.filter((i) => selectedPaths.has(i.path) && !i.state).map((i) => i.path)
      : [item.path];
    onFileDragStart?.(paths, !!basketMode);
    invoke('start_file_drag', { paths }).catch(() => {});
  };
  const handleDragStart = (e: React.DragEvent, item: FileItem) => {
    e.preventDefault();
    // A Google Drive row is dragged by hand below (startGDriveDrag), not through the browser's own drag start
    if (isGDrivePath(item.path)) return;
    startFileDrag(item);
  };

  // A Google Drive item has no local file to hand Explorer (file_drag.rs's OLE drag needs a real path), and the
  // page's own HTML drag would be swallowed the same way (Tauri's window drop handler takes every OLE drop,
  // including one the WebView starts on itself), so it is tracked by hand: once the pointer has moved a few
  // pixels with the button down, the drag "starts" (onFileDragStart) and every further move reports the point
  // under it for the hover outline; releasing the button reports that point as the drop (onGDriveDrop), where
  // App finds the target itself, the same way a real drop does.
  const gdriveDragRef = useRef(false);
  const startGDriveDrag = (item: FileItem, x0: number, y0: number) => {
    const paths = selectedPaths.has(item.path)
      ? items.filter((i) => selectedPaths.has(i.path) && !i.state).map((i) => i.path)
      : [item.path];
    gdriveDragRef.current = false;
    const move = (m: MouseEvent) => {
      if ((m.buttons & 1) === 0) return stop(m);
      if (!gdriveDragRef.current) {
        if (Math.abs(m.clientX - x0) < 4 && Math.abs(m.clientY - y0) < 4) return;
        gdriveDragRef.current = true;
        shiftDragRef.current = true; // swallow the click that follows, like the local Shift-drag below
        onFileDragStart?.(paths, !!basketMode);
      }
      onGDriveDragOver?.(m.clientX, m.clientY);
    };
    const stop = (m: MouseEvent) => {
      window.removeEventListener('mousemove', move);
      window.removeEventListener('mouseup', stop);
      if (gdriveDragRef.current) onGDriveDrop?.(paths, m.clientX, m.clientY, m.shiftKey);
      gdriveDragRef.current = false;
    };
    window.addEventListener('mousemove', move);
    window.addEventListener('mouseup', stop);
  };

  // Chromium never starts an HTML drag when Shift is held as the button goes down (it reads Shift+press as
  // "extend the text selection"), so a drag begun with Shift (to move) is noticed here: once the pointer has
  // moved a few pixels with the button still down, the file drag starts. The Shift+Click that may follow the
  // drag is swallowed, so it does not range-select.
  const shiftDragRef = useRef(false);
  const handleRowMouseDown = (e: React.MouseEvent, item: FileItem) => {
    shiftDragRef.current = false;
    if (e.button !== 0) return;
    if (isGDrivePath(item.path)) {
      if (item.state) return; // a gone / new basket entry: nothing to drag (not that a Drive item is ever one)
      startGDriveDrag(item, e.clientX, e.clientY);
      return;
    }
    if (!e.shiftKey) return;
    const x0 = e.clientX;
    const y0 = e.clientY;
    const move = (m: MouseEvent) => {
      if ((m.buttons & 1) === 0) return stop();
      if (Math.abs(m.clientX - x0) < 4 && Math.abs(m.clientY - y0) < 4) return;
      stop();
      shiftDragRef.current = true;
      startFileDrag(item);
    };
    const stop = () => {
      window.removeEventListener('mousemove', move);
      window.removeEventListener('mouseup', stop);
    };
    window.addEventListener('mousemove', move);
    window.addEventListener('mouseup', stop);
  };
  const handleRowClick = (e: React.MouseEvent, item: FileItem) => {
    if (shiftDragRef.current) {
      shiftDragRef.current = false;
      return;
    }
    onItemClick(item, e);
  };

  // A basket in the list takes dropped items as links: App finds it under the pointer by this attribute
  const basketDropProps = (item: FileItem) => (isBasket(item) ? { 'data-drop-basket': item.path } : {});

  // Double-click / Enter: a gone or new basket item opens nothing; a folder opens (inside a basket: its linked view)
  const openItem = (item: FileItem) => {
    if (item.state) return;
    if (item.is_dir) onOpenDirectory(item.path);
    else onOpenFile(item);
  };

  // Unified Context Menu Trigger for Files and Folders (Selected or Unselected)
  const handleItemContextMenu = (e: React.MouseEvent, item: FileItem) => {
    e.preventDefault();
    e.stopPropagation();
    onItemContextSelect(item); // Selects the item unless it's already part of the selection
    setShowNewSubmenu(false);
    const posX = e.clientX; // kept on-screen by useMenuPosition
    const posY = e.clientY;
    setContextMenu({
      x: posX,
      y: posY,
      item,
    });
  };

  // Context Menu Trigger for Background Empty Space
  const handleBackgroundContextMenu = (e: React.MouseEvent) => {
    e.preventDefault();
    e.stopPropagation();
    setShowNewSubmenu(false);
    const posX = e.clientX; // kept on-screen by useMenuPosition
    const posY = e.clientY;
    setContextMenu({
      x: posX,
      y: posY,
      item: null,
    });
  };

  // Actions
  const handleOpenItem = (item: FileItem) => {
    setContextMenu(null);
    openItem(item);
  };

  // Open with: start the file in a chosen program and count the use (the menu lists the most used ones)
  const openWithApp = (item: FileItem, appPath: string, appName: string) => {
    setContextMenu(null);
    invoke('open_with_app', { app: appPath, path: item.path })
      .then(() => {
        const next = recordUse(openWithApps, appPath, appName, extOf(item.name));
        setOpenWithApps(next);
        saveOpenWith(next);
      })
      .catch((err) => {
        alert(String(err));
        const next = removeApp(openWithApps, appPath); // a program that is gone leaves the list
        setOpenWithApps(next);
        saveOpenWith(next);
      });
  };

  // "Open with" hover: load the programs Windows lists for this file type once (apps = null while loading),
  // so its Recommended section and the nested "Other programs" flyout both have the list without a second call.
  const openWithHover = (item: FileItem) => {
    setShowNewSubmenu(false);
    setShowVarSubmenu(false);
    setShowOpenWith(true);
    if (openWithHandlers?.item !== item) {
      setOpenWithHandlers({ item, apps: null });
      invoke<{ path: string; name: string; recommended: boolean }[]>('list_app_handlers', { ext: extOf(item.name) })
        .then((apps) => setOpenWithHandlers((cur) => (cur && cur.item === item ? { item, apps } : cur)))
        .catch(() => setOpenWithHandlers((cur) => (cur && cur.item === item ? { item, apps: [] } : cur)));
    }
  };

  // "Browse...": any program from a file dialog
  const browseApp = (item: FileItem) => {
    setContextMenu(null);
    invoke<[string, string] | null>('pick_app')
      .then((app) => {
        if (app) openWithApp(item, app[0], app[1]);
      })
      .catch((err) => alert(String(err)));
  };

  // Creates with a free name, then immediately opens the Rename box on it, selected, like File Explorer.
  const handleCreateFolder = () => {
    setContextMenu(null);
    setShowNewSubmenu(false);
    onCreateNew('folder');
  };

  const handleCreateTextFile = () => {
    setContextMenu(null);
    setShowNewSubmenu(false);
    onCreateNew('file');
  };

  const handleOpenShortcutModal = () => {
    const defaultTarget = contextMenu?.item ? contextMenu.item.path : currentPath;
    const defaultName = contextMenu?.item
      ? `${contextMenu.item.name} - Shortcut.lnk`
      : 'New Shortcut.lnk';
    setContextMenu(null);
    setShowNewSubmenu(false);
    setShowShortcutModal({
      name: defaultName,
      targetPath: defaultTarget,
    });
  };

  const handleCreateShortcutSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!showShortcutModal || !currentPath) return;
    invoke<string>('create_shortcut', {
      parentDir: currentPath,
      name: showShortcutModal.name,
      targetPath: showShortcutModal.targetPath,
    })
      .then(() => {
        setShowShortcutModal(null);
        onRefresh?.();
      })
      .catch((err) => alert(err));
  };

  const handleAddQA = () => {
    if (onAddQuickAccess) {
      if (contextMenu?.item && contextMenu.item.is_dir) {
        onAddQuickAccess({
          label: contextMenu.item.name,
          path: contextMenu.item.path,
          icon_type: isGDrivePath(contextMenu.item.path) ? 'gdrive' : 'folder',
        });
      } else if (currentPath) {
        let label = 'Folder';
        if (isGDrivePath(currentPath)) {
          label = currentPath === 'gdrive://root' || currentPath === 'gdrive:' ? 'Google Drive' : getCachedGDriveFolderName(currentPath) || 'Drive Folder';
        } else {
          const parts = currentPath.split(/[\\/]/).filter(Boolean);
          label = parts.length > 0 ? parts[parts.length - 1] : currentPath;
        }
        onAddQuickAccess({
          label,
          path: currentPath,
          icon_type: isGDrivePath(currentPath) ? 'gdrive' : 'folder',
        });
      }
    }
    setContextMenu(null);
  };

  const handleOpenRenameModal = (item: FileItem) => {
    setContextMenu(null);
    // The real file name: in search results `item.name` is a display path like "./sub/file.txt". A basket is
    // renamed without its .basket, which stays. In Google Drive, item.name is the actual name.
    const real = isGDrivePath(item.path) ? item.name : (item.path.split(/[\\/]/).filter(Boolean).pop() ?? item.name);
    setShowRenameModal({ item, newName: isBasket(item) ? real.replace(/\.basket$/i, '') : real });
  };

  // F2 / New folder / New file (App bumps renameTrigger) opens the same box as right-click, Rename. Compared
  // against a ref, not just "renameTrigger !== 0": toggling Dual Pane remounts this component (single-pane and
  // dual-pane are separate branches in App.tsx), and a fresh mount must treat an already-bumped renameTrigger it
  // inherits as a prop as the current baseline, not as a brand-new trigger to replay on whatever is highlighted.
  const seenRenameTriggerRef = useRef(renameTrigger);
  useEffect(() => {
    if (renameTrigger === seenRenameTriggerRef.current) return;
    seenRenameTriggerRef.current = renameTrigger;
    if (!active) return;
    const selected = items.filter((i) => selectedPaths.has(i.path));
    if (selected.length === 1) handleOpenRenameModal(selected[0]);
  }, [renameTrigger]);

  const handleRenameSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!showRenameModal) return;
    const { item, newName } = showRenameModal;
    const name = isBasket(item) && !/\.basket$/i.test(newName.trim()) ? `${newName.trim()}.basket` : newName;
    invoke<string>('rename_item', { oldPath: item.path, newName: name })
      .then((to) => {
        setShowRenameModal(null);
        onRenamed(item.path, to);
      })
      .catch((err) => alert(err));
  };

  // Context-menu actions close the menu, then run the App-level selection action
  // Right-clicking a plain folder: Paste goes into it (like File Explorer), not into the open folder
  const pasteTarget =
    contextMenu?.item && contextMenu.item.is_dir && !basketMode && !isBasket(contextMenu.item)
      ? contextMenu.item.path
      : undefined;

  const runMenuAction = (action: () => void) => () => {
    setContextMenu(null);
    setShowNewSubmenu(false);
    action();
  };

  // Arrow for the direction; with more than one sort level, the level number (1 = main sort) beside it
  const renderSortIndicator = (col: ColumnId) => {
    const i = sortLevels.findIndex((l) => l.column === col);
    if (i < 0) return null;
    const Arrow = sortLevels[i].order === 'asc' ? ArrowUp : ArrowDown;
    return (
      <span className="sort-ind">
        <Arrow size={12} />
        {sortLevels.length > 1 && <span className="sort-rank">{i + 1}</span>}
      </span>
    );
  };

  // Right-click on a column header: sort choices, date comparison, hide / choose columns
  const [headerMenu, setHeaderMenu] = useState<{ x: number; y: number; col: ColumnId } | null>(null);
  const headerPos = useMenuPosition(headerMenu);
  const [showGroupSub, setShowGroupSub] = useState<boolean>(false); // the "Group by" list in the header menu
  useEffect(() => setShowGroupSub(false), [headerMenu]);
  const groupSubRef = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const el = groupSubRef.current;
    if (!showGroupSub || !el) return;
    el.style.top = '-4px';
    const over = el.getBoundingClientRect().bottom - (window.innerHeight - 4);
    if (over > 0) el.style.top = `${-4 - over}px`;
  }, [showGroupSub]);
  const [groupMenu, setGroupMenu] = useState<{ x: number; y: number; index: number } | null>(null);
  const groupPos = useMenuPosition(groupMenu);
  // in a basket every item lives somewhere else, so its Location is always shown
  const columns = basketMode
    ? visibleColumns(colPrefs.visible.includes('location') ? colPrefs : { ...colPrefs, visible: [...colPrefs.visible, 'location'] })
    : visibleColumns(colPrefs);
  const SORT_TIP =
    'Click: sort by this column (click again to reverse)\nShift+Click: add as the next sort level (1, 2, 3 ...)\nRight-click: more sort options';
  const runHeader = (action: () => void) => () => {
    setHeaderMenu(null);
    action();
  };

  // "Open with" menu data: the previously-used app for this file's extension (shown directly above "Open
  // with", like File Explorer's quick pick), and the Recommended / Other programs split of the fetched list.
  const canOpenWith = !!contextMenu?.item && !contextMenu.item.is_dir && !isBasket(contextMenu.item) && !isGDrivePath(contextMenu.item.path);
  const previousApp = canOpenWith ? topApps(openWithApps, extOf(contextMenu!.item!.name), 1)[0] : undefined;
  const handlersForItem = contextMenu?.item && openWithHandlers?.item === contextMenu.item ? openWithHandlers.apps : null;
  const handlersLoading = handlersForItem === null;
  const recommendedApps = handlersForItem ? handlersForItem.filter((a) => a.recommended) : [];
  // The "Choose App..." pop-up outlives the menu (which closes), so it reads the fetched list by its own item
  const chooserApps = chooserItem && openWithHandlers?.item === chooserItem ? openWithHandlers.apps : null;
  useEffect(() => {
    if (!chooserItem || openWithHandlers?.item === chooserItem) return;
    setOpenWithHandlers({ item: chooserItem, apps: null });
    invoke<{ path: string; name: string; recommended: boolean }[]>('list_app_handlers', { ext: extOf(chooserItem.name) })
      .then((apps) => setOpenWithHandlers((cur) => (cur && cur.item === chooserItem ? { item: chooserItem, apps } : cur)))
      .catch(() => setOpenWithHandlers((cur) => (cur && cur.item === chooserItem ? { item: chooserItem, apps: [] } : cur)));
  }, [chooserItem, openWithHandlers]);
  const chooserIconOf = useAppIcons((chooserApps ?? []).map((a) => a.path), 16);
  const appIconPaths = [...(previousApp ? [previousApp.path] : []), ...(handlersForItem ?? []).map((a) => a.path)];
  const appIconOf = useAppIcons(appIconPaths, 13);
  const appIcon = (path: string) => {
    const url = appIconOf(path);
    return url ? (
      <img src={url} width={13} height={13} style={{ flexShrink: 0, borderRadius: 2 }} />
    ) : (
      <AppWindow size={13} style={{ color: 'var(--text-muted)' }} />
    );
  };

  // empty space standing in for the items that are not drawn (see useWindowed)
  const gridSpacer = (h: number) => (h > 0 ? <div data-spacer="1" style={{ gridColumn: '1 / -1', height: h }} /> : null);
  const tableSpacer = (h: number) => (
    <tr data-spacer="1" style={{ height: h }}>
      <td colSpan={columns.length} style={{ padding: 0, border: 0, height: h }} />
    </tr>
  );

  // One Thumbnails-view card: a real picture when one is available (a local image/video/document, or on
  // Google Drive Drive's own content thumbnail for images, video, PDF, Docs/Sheets/Slides, Word, Excel, ...),
  // else the icon.
  const renderThumbCard = (item: FileItem) => {
    const isSelected = selectedPaths.has(item.path);
    const isImage = !item.is_dir && IMAGE_THUMB_EXTS.has(item.ext.toLowerCase());
    const shellPic = videoThumb(item) || docThumb(item);
    const drivePic = gdriveThumb(item);
    const textPic = textPreview(item);
    const isMarkdownPic = !!textPic && MARKDOWN_THUMB_EXTS.has(item.ext.toLowerCase());
    return (
      <div
        key={item.path}
        className={`grid-card ${isSelected ? 'selected' : ''} ${cutSet.has(item.path) ? 'cut' : ''} ${rowExtra(item)}`}
        {...basketDropProps(item)}
        onClick={(e) => handleRowClick(e, item)}
        onMouseDown={(e) => handleRowMouseDown(e, item)}
        onDoubleClick={() => openItem(item)}
        onContextMenu={(e) => handleItemContextMenu(e, item)}
        draggable
        onDragStart={(e) => handleDragStart(e, item)}
        title={shownName(item)}
      >
        <div className="grid-card-thumb">
          {shellPic ? (
            <img src={shellPic} alt={item.name} className="grid-thumb-img" draggable={false} />
          ) : drivePic ? (
            <img src={drivePic} alt={item.name} className="grid-thumb-img" draggable={false} />
          ) : isImage ? (
            <ImageThumbnail path={item.path} name={item.name} fallbackIcon={getFileIcon(item, 36)} />
          ) : isMarkdownPic ? (
            <div className="grid-thumb-text" dangerouslySetInnerHTML={{ __html: markdownThumbHtml(textPic) }} />
          ) : textPic ? (
            <pre className="grid-thumb-text">{textPic}</pre>
          ) : (
            getFileIcon(item, 36)
          )}
        </div>
        <div className="grid-card-name" style={nameIsOrange(item) ? { color: 'var(--tree-folder-today-stroke)' } : undefined}>
          {shownName(item)}
        </div>
      </div>
    );
  };

  // The Thumbnails view's grid, for any folder (local, basket, LAN or Google Drive): a slim folder strip
  // pinned at the top (stays visible while the files below it scroll, like Google Drive's own web view),
  // files as content-thumbnail cards in their own section underneath, with a ruled line between the two so
  // files never look like they continue the folder row.
  const renderThumbnailsSplitGrid = () => {
    const folders = items.filter((i) => i.is_dir);
    const files = thumbFiles;
    return (
      <div className="file-grid-split" ref={win.scrollRef} onClick={handleBackgroundClick}>
        {isLanPath(currentPath) && items.length === 0 && (
          <div style={{ textAlign: 'center', padding: '40px 24px', color: 'var(--text-muted)' }}>
            <div style={{ maxWidth: 440, margin: '0 auto', display: 'flex', flexDirection: 'column', alignItems: 'center', gap: 10 }}>
              <div style={{
                width: 44,
                height: 44,
                borderRadius: '50%',
                background: 'rgba(16, 185, 129, 0.12)',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                color: '#10b981',
              }}>
                <Smartphone size={22} />
              </div>
              <div style={{ fontSize: 14, fontWeight: 600, color: 'var(--text-main)' }}>
                Mobile Drop is Ready to Transfer
              </div>
              <div style={{ fontSize: 12, color: 'var(--text-dim)', lineHeight: 1.5, textAlign: 'center' }}>
                <div><b>📤 Send to Mobile:</b> Select files in your other pane and press <b>F5 (Copy)</b> or drag them here.</div>
                <div style={{ marginTop: 4 }}><b>📥 Receive on Notebook:</b> On your phone screen, tap <b>"Choose Photo or File"</b>. Received files save to: <b>{lanStatus?.incoming_label || 'Downloads'}</b>.</div>
              </div>
              <div style={{ display: 'flex', gap: 8, marginTop: 4 }}>
                <button className="lan-panel-btn" onClick={() => openLanIncomingFolder()}>
                  <FolderOpen size={12} />
                  <span>Open {lanStatus?.incoming_label || 'Downloads'}</span>
                </button>
                <button className="lan-panel-btn" onClick={() => setShowLanQr(true)}>
                  <QrCode size={12} />
                  <span>Show QR Code</span>
                </button>
              </div>
            </div>
          </div>
        )}
        {folders.length > 0 && (
          <div className="folder-strip-sticky">
            <div className="grid-section-label">Folders</div>
            <div className="folder-strip-row">
              {folders.map((item) => {
                const isSelected = selectedPaths.has(item.path);
                return (
                  <div
                    key={item.path}
                    className={`folder-chip ${isSelected ? 'selected' : ''} ${rowExtra(item)}`}
                    {...basketDropProps(item)}
                    onClick={(e) => handleRowClick(e, item)}
                    onMouseDown={(e) => handleRowMouseDown(e, item)}
                    onDoubleClick={() => openItem(item)}
                    onContextMenu={(e) => handleItemContextMenu(e, item)}
                    draggable
                    onDragStart={(e) => handleDragStart(e, item)}
                    title={shownName(item)}
                  >
                    <span className="folder-chip-icon">{getFileIcon(item, 16)}</span>
                    <span
                      className="folder-chip-name"
                      style={nameIsOrange(item) ? { color: 'var(--tree-folder-today-stroke)' } : undefined}
                    >
                      {shownName(item)}
                    </span>
                  </div>
                );
              })}
            </div>
          </div>
        )}
        {files.length > 0 && (
          <div className="files-section">
            <div className="grid-section-label">Files</div>
            <div className="file-grid file-grid-nested" ref={win.contentRef as React.Ref<HTMLDivElement>}>
              {gridSpacer(win.range.padTop)}
              {files.slice(win.range.first, win.range.last).map((item) => renderThumbCard(item))}
              {gridSpacer(win.range.padBottom)}
            </div>
          </div>
        )}
      </div>
    );
  };

  return (
    <div
      className="main-file-panel"
      onContextMenu={handleBackgroundContextMenu}
    >
      {isLanPath(currentPath) && (
        <div style={{
          display: 'flex',
          alignItems: 'center',
          justifyContent: 'space-between',
          padding: '6px 14px',
          background: 'rgba(16, 185, 129, 0.08)',
          borderBottom: '1px solid rgba(16, 185, 129, 0.2)',
          fontSize: 12,
          flexShrink: 0,
        }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
            <Smartphone size={14} style={{ color: '#10b981' }} />
            <span style={{ fontWeight: 600, color: 'var(--text-main)' }}>Mobile Drop</span>
            {lanStatus?.is_client_connected ? (
              <span style={{ fontSize: 10, color: '#10b981', background: 'rgba(16, 185, 129, 0.15)', padding: '2px 6px', borderRadius: 4 }}>
                ● Connected ({lanStatus.connected_client_name || 'Phone'})
              </span>
            ) : lanStatus?.paired_devices && lanStatus.paired_devices.length > 0 ? (
              <span style={{ fontSize: 10, color: '#38bdf8', background: 'rgba(56, 189, 248, 0.15)', padding: '2px 6px', borderRadius: 4 }}>
                Permanent Paired ({lanStatus.paired_devices[0].name})
              </span>
            ) : (
              <span style={{ fontSize: 10, color: 'var(--text-muted)', background: 'rgba(255, 255, 255, 0.05)', padding: '2px 6px', borderRadius: 4 }}>
                Ready to pair
              </span>
            )}
            <span style={{ color: 'var(--text-muted)' }}>— {items.length} file{items.length === 1 ? '' : 's'}</span>
          </div>
          <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
            <button
              className="lan-panel-btn"
              onClick={() => openLanIncomingFolder()}
              title="Open the folder on your notebook where received files are stored"
            >
              <FolderOpen size={12} />
              <span>Incoming Folder</span>
            </button>
            <button
              className="lan-panel-btn"
              onClick={() => setShowLanQr((prev) => !prev)}
              title="Toggle QR Code display"
            >
              <QrCode size={12} />
              <span>{showLanQr ? 'Show File List' : 'Show QR Code'}</span>
            </button>
          </div>
        </div>
      )}
      {isLanPath(currentPath) && showLanQr ? (
        <LanPanelEmptyView onRefresh={onRefresh} onShowFiles={() => setShowLanQr(false)} />
      ) : viewMode === 'thumbnails' ? (
        renderThumbnailsSplitGrid()
      ) : viewMode === 'tiles' ? (
        <div className="file-tiles-grid" ref={(el) => { win.scrollRef.current = el; win.contentRef.current = el; }} onClick={handleBackgroundClick}>
          {isLanPath(currentPath) && items.length === 0 && (
            <div style={{ textAlign: 'center', padding: '40px 24px', color: 'var(--text-muted)', width: '100%', gridColumn: '1 / -1' }}>
              <div style={{ maxWidth: 440, margin: '0 auto', display: 'flex', flexDirection: 'column', alignItems: 'center', gap: 10 }}>
                <div style={{
                  width: 44,
                  height: 44,
                  borderRadius: '50%',
                  background: 'rgba(16, 185, 129, 0.12)',
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'center',
                  color: '#10b981',
                }}>
                  <Smartphone size={22} />
                </div>
                <div style={{ fontSize: 14, fontWeight: 600, color: 'var(--text-main)' }}>
                  Mobile Drop is Ready to Transfer
                </div>
                <div style={{ fontSize: 12, color: 'var(--text-dim)', lineHeight: 1.5, textAlign: 'center' }}>
                  <div><b>📤 Send to Mobile:</b> Select files in your other pane and press <b>F5 (Copy)</b> or drag them here.</div>
                  <div style={{ marginTop: 4 }}><b>📥 Receive on Notebook:</b> On your phone screen, tap <b>"Choose Photo or File"</b>. Received files save to: <b>{lanStatus?.incoming_label || 'Downloads'}</b>.</div>
                </div>
                <div style={{ display: 'flex', gap: 8, marginTop: 4 }}>
                  <button
                    className="lan-panel-btn"
                    onClick={() => openLanIncomingFolder()}
                  >
                    <FolderOpen size={12} />
                    <span>Open {lanStatus?.incoming_label || 'Downloads'}</span>
                  </button>
                  <button
                    className="lan-panel-btn"
                    onClick={() => setShowLanQr(true)}
                  >
                    <QrCode size={12} />
                    <span>Show QR Code</span>
                  </button>
                </div>
              </div>
            </div>
          )}
          {gridSpacer(win.range.padTop)}
          {items.slice(win.range.first, win.range.last).map((item) => {
            const isSelected = selectedPaths.has(item.path);
            const fileTypeStr = item.is_dir
              ? 'File Folder'
              : isBasket(item)
              ? 'Basket'
              : item.ext
              ? `${item.ext.toUpperCase()} File`
              : 'File';
            const isImage =
              !item.is_dir &&
              ['png', 'jpg', 'jpeg', 'webp', 'gif', 'bmp', 'svg', 'ico'].includes(
                item.ext.toLowerCase()
              );
            return (
              <div
                key={item.path}
                className={`tile-card ${isSelected ? 'selected' : ''} ${cutSet.has(item.path) ? 'cut' : ''} ${rowExtra(item)}`}
                {...basketDropProps(item)}
                onClick={(e) => handleRowClick(e, item)}
                onMouseDown={(e) => handleRowMouseDown(e, item)}
                onDoubleClick={() => openItem(item)}
                onContextMenu={(e) => handleItemContextMenu(e, item)}
                draggable
                onDragStart={(e) => handleDragStart(e, item)}
              >
                <div className="tile-thumb">
                  {videoThumb(item) ? (
                    <img src={videoThumb(item)} alt={item.name} draggable={false} />
                  ) : isImage ? (
                    <ImageThumbnail
                      path={item.path}
                      name={item.name}
                      fallbackIcon={getFileIcon(item, 28)}
                    />
                  ) : (
                    getFileIcon(item, 28)
                  )}
                </div>
                <div className="tile-info">
                  <div
                    className="tile-name"
                    title={shownName(item)}
                    style={nameIsOrange(item) ? { color: 'var(--tree-folder-today-stroke)' } : undefined}
                  >
                    {shownName(item)}
                  </div>
                  <div className="tile-detail">
                    <span className="tile-type">{fileTypeStr}</span>
                    <span className="tile-sep">•</span>
                    <span className="tile-size">
                      {item.is_dir ? '—' : isBasket(item) && item.links !== undefined ? `${item.links} link${item.links === 1 ? '' : 's'}` : item.size_formatted}
                    </span>
                  </div>
                  <div className="tile-date">{item.modified}</div>
                </div>
              </div>
            );
          })}
          {gridSpacer(win.range.padBottom)}
        </div>
      ) : (
        <div className="file-table-wrapper" ref={win.scrollRef} onClick={handleBackgroundClick}>
          <table className="file-table">
            <thead>
              <tr>
                {columns.map((col) => (
                  <th
                    key={col.id}
                    // no inline position: the stylesheet makes headers sticky (they stay on top while the list
                    // scrolls), which also anchors the absolutely placed column resizer
                    style={{ width: colWidths[col.id], textAlign: col.right ? 'right' : 'left' }}
                    onClick={(e) => onSortClick(col.id, e.shiftKey || e.ctrlKey)}
                    onMouseDown={(e) => {
                      if (e.shiftKey) e.preventDefault(); // no text selection while adding a sort level
                    }}
                    onContextMenu={(e) => {
                      e.preventDefault();
                      e.stopPropagation();
                      setContextMenu(null);
                      setHeaderMenu({ x: e.clientX, y: e.clientY, col: col.id });
                    }}
                    title={SORT_TIP}
                  >
                    {col.label} {renderSortIndicator(col.id)}
                    {groups.some((g) => g.column === col.id) && (
                      <span className="group-ind" title="Grouped by this column">
                        <Layers size={11} />
                      </span>
                    )}
                    <div
                      className="column-resizer"
                      onMouseDown={(e) => handleResizeStart(e, col.id)}
                      onClick={(e) => e.stopPropagation()}
                      title={`Drag to resize ${col.label} column`}
                    />
                  </th>
                ))}
              </tr>
            </thead>
            <tbody ref={win.contentRef as React.Ref<HTMLTableSectionElement>}>
              {win.range.padTop > 0 && tableSpacer(win.range.padTop)}
              {isLanPath(currentPath) && rows.length === 0 && (
                <tr>
                  <td colSpan={columns.length} style={{ textAlign: 'center', padding: '40px 20px', color: 'var(--text-muted)' }}>
                    <div style={{ maxWidth: 460, margin: '0 auto', display: 'flex', flexDirection: 'column', alignItems: 'center', gap: 10 }}>
                      <div style={{
                        width: 44,
                        height: 44,
                        borderRadius: '50%',
                        background: 'rgba(16, 185, 129, 0.12)',
                        display: 'flex',
                        alignItems: 'center',
                        justifyContent: 'center',
                        color: '#10b981',
                      }}>
                        <Smartphone size={22} />
                      </div>
                      <div style={{ fontSize: 14, fontWeight: 600, color: 'var(--text-main)' }}>
                        Mobile Drop is Ready to Transfer
                      </div>
                      <div style={{ fontSize: 12, color: 'var(--text-dim)', lineHeight: 1.5, textAlign: 'center' }}>
                        <div><b>📤 Send to Mobile:</b> Select files in your other pane and press <b>F5 (Copy)</b> or drag them here.</div>
                        <div style={{ marginTop: 4 }}><b>📥 Receive on Notebook:</b> On your phone screen, tap <b>"Choose Photo or File"</b>. Received files save to: <b>{lanStatus?.incoming_label || 'Downloads'}</b>.</div>
                      </div>
                      <div style={{ display: 'flex', gap: 8, marginTop: 4 }}>
                        <button
                          className="lan-panel-btn"
                          onClick={() => openLanIncomingFolder()}
                        >
                          <FolderOpen size={12} />
                          <span>Open {lanStatus?.incoming_label || 'Downloads'}</span>
                        </button>
                        <button
                          className="lan-panel-btn"
                          onClick={() => setShowLanQr(true)}
                        >
                          <QrCode size={12} />
                          <span>Show QR Code</span>
                        </button>
                      </div>
                    </div>
                  </td>
                </tr>
              )}
              {rows.slice(win.range.first, win.range.last).map((row, sliceIndex) => {
                const rowIndex = win.range.first + sliceIndex;
                if (row.kind === 'group') {
                  return (
                    <tr
                      key={`g:${row.id}`}
                      className="group-row"
                      onClick={() => onToggleGroup(row.id)}
                      onContextMenu={(e) => {
                        e.preventDefault();
                        e.stopPropagation();
                        setContextMenu(null);
                        setGroupMenu({ x: e.clientX, y: e.clientY, index: rowIndex });
                      }}
                    >
                      <td
                        colSpan={columns.length}
                        className="group-cell"
                        style={{ top: 28 }}
                        title={`${row.count} item${row.count === 1 ? '' : 's'}${row.bytes > 0 ? ` · ${formatBytes(row.bytes)}` : ''}\n${
                          row.collapsed ? 'Click to open' : 'Click to collapse'
                        }`}
                      >
                        <span className="group-content">
                          {row.labels.map((label, k) => (
                            <React.Fragment key={k}>
                              <span className="group-label">{label}</span>
                              {!(row.collapsed && k === row.labels.length - 1) && (
                                <span
                                  className="group-sep"
                                  title={`Collapse ${row.labels[k]}`}
                                  onClick={(e) => {
                                    e.stopPropagation();
                                    onToggleGroup(row.ids[k]);
                                  }}
                                >
                                  <ChevronRight size={12} />
                                </span>
                              )}
                            </React.Fragment>
                          ))}
                          {row.collapsed && <ChevronDown size={13} className="group-down" />}
                        </span>
                      </td>
                    </tr>
                  );
                }
                const item = row.item;
                const isSelected = selectedPaths.has(item.path);
                return (
                  <tr
                    key={item.path}
                    className={`file-row ${isSelected ? 'selected' : ''} ${cutSet.has(item.path) ? 'cut' : ''} ${rowExtra(item)}`}
                    {...basketDropProps(item)}
                    onClick={(e) => handleRowClick(e, item)}
                    onMouseDown={(e) => handleRowMouseDown(e, item)}
                    onDoubleClick={() => openItem(item)}
                    onContextMenu={(e) => handleItemContextMenu(e, item)}
                    draggable
                    onDragStart={(e) => handleDragStart(e, item)}
                  >
                    {columns.map((col) =>
                      col.id === 'name' ? (
                        <td key="name">
                          <div style={{ display: 'flex', alignItems: 'center', gap: 8, minWidth: 0 }}>
                            {/* a narrow column cuts the end of the name (with "..."), never the icon */}
                            <span style={{ display: 'flex', flexShrink: 0 }}>{getFileIcon(item)}</span>
                            <span
                              style={{
                                fontWeight: 400,
                                color: item.state
                                  ? 'var(--text-dim)'
                                  : nameIsOrange(item)
                                    ? 'var(--tree-folder-today-stroke)'
                                    : 'var(--text-main)',
                                fontStyle: item.state ? 'italic' : undefined,
                                minWidth: 0,
                                overflow: 'hidden',
                                textOverflow: 'ellipsis',
                                whiteSpace: 'nowrap',
                              }}
                              title={
                                item.state === 'gone'
                                  ? `Not found at ${item.path} (moved or deleted). Right-click: Clear${basketMode?.atTop ? ' or Relink...' : ''}`
                                  : item.state === 'new'
                                    ? 'New in this linked folder, not linked yet. Right-click: Link or Clear'
                                    : shownName(item)
                              }
                            >
                              {shownName(item)}
                            </span>
                          </div>
                        </td>
                      ) : (
                        <td
                          key={col.id}
                          style={{ textAlign: col.right ? 'right' : 'left', color: 'var(--text-muted)', fontSize: 11 }}
                          title={col.id === 'location' ? cellText(col.id, item, colPrefs) : undefined}
                        >
                          {cellText(col.id, item, colPrefs, details[detailKey(item)], appByExt)}
                        </td>
                      )
                    )}
                  </tr>
                );
              })}
              {win.range.padBottom > 0 && tableSpacer(win.range.padBottom)}
            </tbody>
          </table>
        </div>
      )}

      {/* Group header right-click menu */}
      {groupMenu && (
        <>
          <div
            className="context-menu-overlay"
            onClick={() => setGroupMenu(null)}
            onContextMenu={(e) => {
              e.preventDefault();
              setGroupMenu(null);
            }}
          />
          <div className="context-menu" ref={groupPos.ref} style={groupPos.style}>
            {(() => {
              const run = (action: () => void) => () => {
                setGroupMenu(null);
                action();
              };
              const head = rows[groupMenu.index];
              const levels = head && head.kind === 'group' ? head.labels : [];
              return (
                <>
                  {levels.map((_, level) => {
                    const files = itemsInGroup(rows, groupMenu.index, level);
                    const path = levels.slice(0, level + 1).join(' > ');
                    return (
                      <div
                        key={level}
                        className={`context-menu-item ${files.length ? '' : 'disabled'}`}
                        onClick={files.length ? run(() => onSelectGroup(files)) : undefined}
                      >
                        <span>
                          Select {path} ({files.length})
                        </span>
                      </div>
                    );
                  })}
                  {head && head.kind === 'group' && (
                    <div className="context-menu-item" onClick={run(() => onToggleGroup(head.id))}>
                      <span>{head.collapsed ? 'Open this group' : 'Collapse this group'}</span>
                    </div>
                  )}
                  <div className="context-menu-divider" />
                  <div className="context-menu-item" onClick={run(onCollapseAll)}>
                    <span>Collapse all groups</span>
                  </div>
                  <div className="context-menu-item" onClick={run(onExpandAll)}>
                    <span>Expand all groups</span>
                  </div>
                  <div className="context-menu-divider" />
                  <div className="context-menu-item" onClick={run(onUngroupAll)}>
                    <span>Ungroup all</span>
                  </div>
                </>
              );
            })()}
          </div>
        </>
      )}

      {/* Column header right-click menu */}
      {headerMenu && (() => {
        const col = headerMenu.col;
        const lvl = sortLevels.findIndex((l) => l.column === col);
        const cur = lvl >= 0 ? sortLevels[lvl] : null;
        const only = sortLevels.length === 1 && cur !== null;
        const mark = (on: boolean) => (
          <span style={{ width: 13, display: 'inline-flex' }}>{on ? <Check size={13} /> : null}</span>
        );
        const dateCol = isDateColumn(col) ? col : null;
        const cmp = dateCol ? colPrefs.dateSort[dateCol] : 'datetime';
        const label = COLUMNS.find((c) => c.id === col)?.label ?? '';
        return (
          <>
            <div
              className="context-menu-overlay"
              onClick={() => setHeaderMenu(null)}
              onContextMenu={(e) => {
                e.preventDefault();
                setHeaderMenu(null);
              }}
            />
            <div className="context-menu" ref={headerPos.ref} style={headerPos.style}>
              <div className="context-menu-item" onClick={runHeader(() => onSortSet(col, 'asc', 'only'))}>
                {mark(only && cur!.order === 'asc')}
                <span>Sort {label} ascending</span>
              </div>
              <div className="context-menu-item" onClick={runHeader(() => onSortSet(col, 'desc', 'only'))}>
                {mark(only && cur!.order === 'desc')}
                <span>Sort {label} descending</span>
              </div>
              <div className="context-menu-divider" />
              <div className="context-menu-item" onClick={runHeader(() => onSortSet(col, 'asc', 'then'))}>
                {mark(!!cur && sortLevels.length > 1 && cur.order === 'asc')}
                <span>{cur ? `Level ${lvl + 1}: ascending` : `Then sort by ${label}: ascending (level ${sortLevels.length + 1})`}</span>
              </div>
              <div className="context-menu-item" onClick={runHeader(() => onSortSet(col, 'desc', 'then'))}>
                {mark(!!cur && sortLevels.length > 1 && cur.order === 'desc')}
                <span>{cur ? `Level ${lvl + 1}: descending` : `Then sort by ${label}: descending (level ${sortLevels.length + 1})`}</span>
              </div>
              {cur && sortLevels.length > 1 && (
                <div className="context-menu-item" onClick={runHeader(() => onSortRemove(col))}>
                  {mark(false)}
                  <span>Remove {label} from the sort</span>
                </div>
              )}
              {dateCol && (
                <>
                  <div className="context-menu-divider" />
                  <div className="context-menu-item" onClick={runHeader(() => onDateMode(dateCol, 'dateSort', 'datetime'))}>
                    {mark(cmp === 'datetime')}
                    <span>Sort by date and time</span>
                  </div>
                  <div
                    className="context-menu-item"
                    onClick={runHeader(() => onDateMode(dateCol, 'dateSort', 'date'))}
                    title="Files from the same day count as equal, so the next sort level decides their order"
                  >
                    {mark(cmp === 'date')}
                    <span>Sort by date only (ignore the time)</span>
                  </div>
                </>
              )}
              <div className="context-menu-divider" />
              <div
                className="context-menu-item"
                style={{ justifyContent: 'space-between' }}
                onMouseEnter={() => setShowGroupSub(true)}
                // a submenu closes when the pointer leaves its row (it overlaps the row, so moving into it keeps it open)
                onMouseLeave={() => setShowGroupSub(false)}
                onClick={() => setShowGroupSub(!showGroupSub)}
              >
                <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                  {mark(groups.some((g) => g.column === col))}
                  <span>Group by</span>
                </div>
                <ChevronRight size={13} style={{ color: 'var(--text-dim)' }} />
                {showGroupSub && (
                  <div ref={groupSubRef} className={headerPos.submenuClass} onClick={(e) => e.stopPropagation()}>
                    {(() => {
                      const chosen = groups.find((g) => g.column === col)?.buckets ?? [];
                      const dates = isDateColumn(col);
                      return (
                        <>
                          {dates && (
                            <div className="context-menu-hint">
                              Tick one or more. They are joined in the order you tick them.
                            </div>
                          )}
                          {BUCKETS[col].map((b) => {
                            const idx = chosen.indexOf(b);
                            return (
                              <React.Fragment key={b}>
                                {dates && b === 'relative' && <div className="context-menu-divider" />}
                                <div
                                  className="context-menu-item"
                                  title={BUCKET_EXAMPLE[b] ? `Example: ${BUCKET_EXAMPLE[b]}` : undefined}
                                  onClick={() => onGroupColumn(col, toggleBucket(col, chosen, b))}
                                >
                                  {mark(idx >= 0)}
                                  <span style={{ flex: 1, whiteSpace: 'nowrap' }}>{BUCKET_LABEL[b]}</span>
                                  {dates && idx >= 0 && chosen.length > 1 && <span className="group-order">{idx + 1}</span>}
                                </div>
                              </React.Fragment>
                            );
                          })}
                          {chosen.length > 0 && (
                            <>
                              <div className="context-menu-divider" />
                              <div className="context-menu-item" onClick={runHeader(() => onUngroupColumn(col))}>
                                {mark(false)}
                                <span>No grouping by {label}</span>
                              </div>
                            </>
                          )}
                        </>
                      );
                    })()}
                  </div>
                )}
              </div>
              {groups.length > 0 && (
                <div className="context-menu-item" onClick={runHeader(onUngroupAll)}>
                  {mark(false)}
                  <span>Ungroup all</span>
                </div>
              )}
              <div className="context-menu-divider" />
              {col !== 'name' && (
                <div className="context-menu-item" onClick={runHeader(() => onHideColumn(col))}>
                  {mark(false)}
                  <span>Hide this column</span>
                </div>
              )}
              <div className="context-menu-item" onClick={runHeader(onOpenColumnSettings)}>
                {mark(false)}
                <span>Choose columns...</span>
              </div>
            </div>
          </>
        );
      })()}

      {/* Unified Custom Right-Click Context Menu Popup: no overlay here, so the mouse can keep moving the
          hover highlight and right-click a different row while this is open, like File Explorer. A click
          or right-click outside it is handled by the window listener above (closeMenuOnOutsideMouseDown). */}
      {contextMenu && (
          <div className="context-menu" ref={menuPos.ref} style={menuPos.style}>
            {contextMenu.item?.state ? (
              // A gone or new item in a basket: only the user's decision about its link
              (() => {
                const it = contextMenu.item!;
                const chosen = items.filter((i) => selectedPaths.has(i.path) && i.state === it.state);
                const targets = chosen.length ? chosen : [it];
                const many = targets.length > 1 ? ` (${targets.length} items)` : '';
                return (
                  <>
                    <div className="context-menu-hint">
                      {it.state === 'gone'
                        ? `Not found at its linked place (moved or deleted).`
                        : 'New in this linked folder; not linked yet.'}
                    </div>
                    {it.state === 'new' && (
                      <div className="context-menu-item" onClick={runMenuAction(() => onBasketLink(targets))}>
                        <Link size={13} style={{ color: 'var(--text-muted)' }} />
                        <span>Link{many}</span>
                      </div>
                    )}
                    {it.state === 'gone' && basketMode?.atTop && targets.length === 1 && (
                      <div className="context-menu-item" onClick={runMenuAction(() => onBasketRelink(it))}>
                        <FolderSearch size={13} style={{ color: 'var(--text-muted)' }} />
                        <span>Relink...</span>
                      </div>
                    )}
                    <div
                      className="context-menu-item"
                      onClick={runMenuAction(() => onBasketClear(targets))}
                      title={it.state === 'gone' ? 'Remove the link' : 'Hide it; it stays where it is and is not shown again'}
                    >
                      <Unlink size={13} style={{ color: 'var(--text-muted)' }} />
                      <span>Clear{many}</span>
                    </div>
                    <div className="context-menu-divider" />
                    <div className="context-menu-item" onClick={runMenuAction(() => onRefresh?.())}>
                      <RefreshCw size={13} style={{ color: 'var(--text-muted)' }} />
                      <span>Refresh</span>
                    </div>
                  </>
                );
              })()
            ) : (
            <>
            {/* Icon + text row (Cut, Copy, Paste, Rename, Delete), like File Explorer's command bar: the five
                most-used actions in one compact row, so they don't also need full-width rows further down. */}
            {contextMenu.item && (
              <>
                <div className="context-menu-toolbar">
                  <div className="context-menu-toolbar-btn" title="Cut" onClick={runMenuAction(onCut)}>
                    <Scissors size={16} />
                    <span>Cut</span>
                  </div>
                  <div className="context-menu-toolbar-btn" title="Copy" onClick={runMenuAction(onCopy)}>
                    <Copy size={16} />
                    <span>Copy</span>
                  </div>
                  <div
                    className={`context-menu-toolbar-btn ${canPaste ? '' : 'disabled'}`}
                    title={pasteTarget ? `Paste into ${contextMenu.item.name}` : 'Paste'}
                    onClick={canPaste ? runMenuAction(() => onPaste(pasteTarget)) : undefined}
                  >
                    <ClipboardPaste size={16} />
                    <span>Paste</span>
                  </div>
                  <div
                    className="context-menu-toolbar-btn"
                    title="Rename"
                    onClick={() =>
                      selectionCount > 1 ? runMenuAction(onBulkRename)() : handleOpenRenameModal(contextMenu.item!)
                    }
                  >
                    <Edit3 size={16} />
                    <span>Rename</span>
                  </div>
                  <div className="context-menu-toolbar-btn" title="Delete" onClick={runMenuAction(onDeleteSelection)}>
                    {basketMode ? <Unlink size={16} /> : <Trash2 size={16} />}
                    <span>Delete</span>
                  </div>
                </div>
                <div className="context-menu-divider" />
              </>
            )}

            {/* New Submenu Trigger (a basket holds only links, and Mobile Drop has no folders: nothing new is
                made inside either) */}
            {!basketMode && !isLanPath(currentPath) && (
            <div
              className="context-menu-item"
              onMouseEnter={() => {
                setShowNewSubmenu(true);
                setShowVarSubmenu(false);
                setShowOpenWith(false);
              }}
              // a submenu closes when the pointer leaves its row (it overlaps the row, so moving into it keeps it open)
              onMouseLeave={() => setShowNewSubmenu(false)}
              onClick={() => setShowNewSubmenu(!showNewSubmenu)}
              style={{ justifyContent: 'space-between' }}
            >
              <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                <Plus size={13} style={{ color: 'var(--text-muted)' }} />
                <span>New</span>
              </div>
              <ChevronRight size={13} style={{ color: 'var(--text-dim)' }} />

              {/* New Submenu Popup */}
              {showNewSubmenu && (
                <div
                  className={menuPos.submenuClass}
                  onClick={(e) => e.stopPropagation()}
                >
                  <div className="context-menu-item" onClick={handleCreateFolder}>
                    <FolderPlus size={13} style={{ color: 'var(--text-muted)' }} />
                    <span>Folder</span>
                  </div>
                  {!isGDrivePath(currentPath) && (
                    <>
                      <div className="context-menu-item" onClick={handleCreateTextFile}>
                        <FilePlus size={13} style={{ color: 'var(--text-muted)' }} />
                        <span>Text Document</span>
                      </div>
                      <div className="context-menu-item" onClick={handleOpenShortcutModal}>
                        <Link size={13} style={{ color: 'var(--text-muted)' }} />
                        <span>Shortcut</span>
                      </div>
                      <div
                        className="context-menu-item"
                        onClick={runMenuAction(onCreateBasket)}
                        title="A basket holds links to files and folders from anywhere"
                      >
                        <ShoppingBasket size={13} style={{ color: 'var(--basket-color)' }} />
                        <span>Basket</span>
                      </div>
                    </>
                  )}
                </div>
              )}
            </div>
            )}

            {contextMenu.item && (
              <div
                className="context-menu-item"
                onMouseEnter={() => {
                  setShowNewSubmenu(false);
                  setShowVarSubmenu(false);
                  setShowOpenWith(false);
                }}
                onClick={() => handleOpenItem(contextMenu.item!)}
              >
                <ExternalLink size={13} style={{ color: 'var(--text-muted)' }} />
                <span>Open</span>
              </div>
            )}

            {contextMenu.item && isGDrivePath(contextMenu.item.path) && (
              <div
                className="context-menu-item"
                onMouseEnter={() => {
                  setShowNewSubmenu(false);
                  setShowVarSubmenu(false);
                  setShowOpenWith(false);
                }}
                onClick={runMenuAction(() => gdriveOpenInBrowser(contextMenu.item!.path))}
                title="Open this file or folder in Google Drive in your web browser"
              >
                <Globe size={13} style={{ color: '#38bdf8' }} />
                <span>Open in Google Drive</span>
              </div>
            )}

            {contextMenu.item && !contextMenu.item.is_dir && !isBasket(contextMenu.item) && (
              <div
                className="context-menu-item"
                onMouseEnter={() => {
                  setShowNewSubmenu(false);
                  setShowVarSubmenu(false);
                  setShowOpenWith(false);
                }}
                onClick={runMenuAction(async () => {
                  const paths = selectedPaths.has(contextMenu.item!.path)
                    ? Array.from(selectedPaths)
                    : [contextMenu.item!.path];
                  try {
                    await shareFilesToLan(paths);
                    onRefresh?.();
                  } catch (e) {
                    alert('Failed to share to phone: ' + e);
                  }
                })}
                title="Send file to phone over Wi-Fi (Google Docs are auto-exported to PDF)"
              >
                <Smartphone size={13} style={{ color: '#10b981' }} />
                <span>Share to Phone (LAN)</span>
              </div>
            )}

            {previousApp && (
              <div
                className="context-menu-item"
                title={previousApp.path}
                onMouseEnter={() => {
                  setShowNewSubmenu(false);
                  setShowVarSubmenu(false);
                  setShowOpenWith(false);
                }}
                onClick={() => openWithApp(contextMenu.item!, previousApp.path, previousApp.name)}
              >
                {appIcon(previousApp.path)}
                <span>{previousApp.name}</span>
              </div>
            )}

            {canOpenWith && (
              <div
                className="context-menu-item"
                onMouseEnter={() => openWithHover(contextMenu.item!)}
                // a submenu closes when the pointer leaves its row (it overlaps the row, so moving into it keeps it open)
                onMouseLeave={() => setShowOpenWith(false)}
                onClick={() => setShowOpenWith(!showOpenWith)}
                style={{ justifyContent: 'space-between' }}
              >
                <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                  <AppWindow size={13} style={{ color: 'var(--text-muted)' }} />
                  <span>Open with</span>
                </div>
                <ChevronRight size={13} style={{ color: 'var(--text-dim)' }} />

                {showOpenWith && (
                  <div className={menuPos.submenuClass} onClick={(e) => e.stopPropagation()}>
                    {handlersLoading && <div className="app-picker-empty">Looking for programs...</div>}
                    {!handlersLoading && recommendedApps.length === 0 && (
                      <div className="app-picker-empty">No recommended programs</div>
                    )}
                    {!handlersLoading &&
                      recommendedApps.map((a) => (
                        <div
                          key={a.path}
                          className="context-menu-item"
                          title={a.path}
                          onClick={() => openWithApp(contextMenu.item!, a.path, a.name)}
                        >
                          {appIcon(a.path)}
                          <span>{a.name}</span>
                        </div>
                      ))}
                    <div className="context-menu-divider" />
                    <div
                      className="context-menu-item"
                      onClick={() => {
                        const it = contextMenu.item!;
                        setContextMenu(null);
                        setChooserItem(it);
                      }}
                    >
                      <FolderSearch size={13} style={{ color: 'var(--text-muted)' }} />
                      <span>Choose App...</span>
                    </div>
                  </div>
                )}
              </div>
            )}

            {basketMode && contextMenu.item && (
              <div className="context-menu-item" onClick={runMenuAction(() => onOpenLocation(contextMenu.item!))}>
                <FolderOpen size={13} style={{ color: 'var(--text-muted)' }} />
                <span>Open file location</span>
              </div>
            )}

            {!basketMode && (
              <>
                <div className="context-menu-divider" />

                <div className="context-menu-item" onClick={handleAddQA}>
                  <BookmarkPlus size={13} style={{ color: 'var(--text-muted)' }} />
                  <span>
                    {contextMenu.item && contextMenu.item.is_dir
                      ? 'Add to Quick Access'
                      : 'Add Current Folder to Quick Access'}
                  </span>
                </div>
              </>
            )}

            {/* Cut, Copy and plain Paste moved into the icon row above when an item was clicked; on empty
                space (no item) Paste still needs its own row, since the icon row doesn't show there. */}
            {(!contextMenu.item ||
              onCopyToOtherPane ||
              (!basketMode && contextMenu.item && isBasket(contextMenu.item))) && <div className="context-menu-divider" />}

            {contextMenu.item && onCopyToOtherPane && (
              <>
                <div className="context-menu-item" onClick={runMenuAction(onCopyToOtherPane)}>
                  <Copy size={13} style={{ color: '#f59e0b' }} />
                  <span>{otherPaneTitle ? `Copy to ${otherPaneTitle}` : 'Copy to other pane'}{selectionCount > 1 ? ` (${selectionCount} items)` : ''}</span>
                  <span className="context-menu-shortcut">F5</span>
                </div>
                {onMoveToOtherPane && (
                  <div className="context-menu-item" onClick={runMenuAction(onMoveToOtherPane)}>
                    <ArrowRightLeft size={13} style={{ color: '#f59e0b' }} />
                    <span>{otherPaneTitle ? `Move to ${otherPaneTitle}` : 'Move to other pane'}{selectionCount > 1 ? ` (${selectionCount} items)` : ''}</span>
                    <span className="context-menu-shortcut">F6</span>
                  </div>
                )}
              </>
            )}
            {!contextMenu.item && (
              <div
                className={`context-menu-item ${canPaste ? '' : 'disabled'}`}
                onClick={canPaste ? runMenuAction(onPaste) : undefined}
              >
                <ClipboardPaste size={13} style={{ color: 'var(--text-muted)' }} />
                <span>Paste</span>
                <span className="context-menu-shortcut">Ctrl+V</span>
              </div>
            )}
            {!basketMode && contextMenu.item && isBasket(contextMenu.item) && (
              <div
                className={`context-menu-item ${canPaste ? '' : 'disabled'}`}
                onClick={canPaste ? runMenuAction(() => onPasteIntoBasket(contextMenu.item!.path)) : undefined}
                title="Add the copied items to this basket as links (the files stay where they are)"
              >
                <ShoppingBasket size={13} style={{ color: 'var(--basket-color)' }} />
                <span>Paste as links into this basket</span>
              </div>
            )}

            {globalVars.length > 0 && !(basketMode && !contextMenu.item) && (
              <>
                <div className="context-menu-divider" />
                <div
                  className="context-menu-item"
                  onMouseEnter={() => {
                    setShowVarSubmenu(true);
                    setShowNewSubmenu(false);
                    setShowOpenWith(false);
                  }}
                  // a submenu closes when the pointer leaves its row (it overlaps the row, so moving into it keeps it open)
                  onMouseLeave={() => setShowVarSubmenu(false)}
                  onClick={() => setShowVarSubmenu(!showVarSubmenu)}
                  style={{ justifyContent: 'space-between' }}
                >
                  <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                    <Terminal size={13} style={{ color: 'var(--text-muted)' }} />
                    <span>Assign to Global Var</span>
                  </div>
                  <ChevronRight size={13} style={{ color: 'var(--text-dim)' }} />

                  {showVarSubmenu && (
                    <div ref={varSubmenuRef} className={menuPos.submenuClass} onClick={(e) => e.stopPropagation()}>
                      {globalVars.map((v) => {
                        const value = summarizeValue(pathVars[v.name] ?? [], currentPath);
                        // On an item: a "selection" variable takes everything selected, an "item" variable only
                        // the clicked one. On empty space both take the current folder.
                        const target = contextMenu.item
                          ? v.takes === 'selection'
                            ? items.filter((i) => selectedPaths.has(i.path) && !i.state).map((i) => i.path)
                            : [contextMenu.item.path]
                          : currentPath
                            ? [currentPath]
                            : [];
                        return (
                          <div
                            key={v.id}
                            className={`context-menu-item ${target.length ? '' : 'disabled'}`}
                            title={(pathVars[v.name] ?? []).join('\n') || v.description}
                            onClick={target.length ? runMenuAction(() => onAssignPathVar(v.name, target)) : undefined}
                          >
                            <span style={{ whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                              {`{${v.name}}`}
                              {value ? `=${value}` : ''}
                              {!contextMenu.item ? ' (this folder)' : ''}
                            </span>
                          </div>
                        );
                      })}
                    </div>
                  )}
                </div>
              </>
            )}

            {contextMenu.item && (
              <>
                <div className="context-menu-divider" />
                <div
                  className={`context-menu-item ${isBusy ? 'disabled' : ''}`}
                  onClick={isBusy ? undefined : runMenuAction(onCompress)}
                >
                  <FileArchive size={13} style={{ color: 'var(--text-muted)' }} />
                  <span>Compress to ZIP{selectionCount > 1 ? ` (${selectionCount} items)` : ''}</span>
                </div>
                {zipSelectionCount > 0 && !basketMode && (
                  <div
                    className={`context-menu-item ${isBusy ? 'disabled' : ''}`}
                    onClick={isBusy ? undefined : runMenuAction(onExtract)}
                  >
                    <PackageOpen size={13} style={{ color: 'var(--text-muted)' }} />
                    <span>Extract ZIP{zipSelectionCount > 1 ? ` (${zipSelectionCount} files)` : ''}</span>
                  </div>
                )}
              </>
            )}

            {/* Plain Rename / Bulk Rename and plain Delete / Remove from basket moved into the icon row
                above; only the extra actions that row has no room for stay as full rows here. */}
            {contextMenu.item && (selectionCount <= 1 && contextMenu.item.is_dir || basketMode) && (
              <div className="context-menu-divider" />
            )}
            {contextMenu.item && selectionCount <= 1 && contextMenu.item.is_dir && (
              <div className="context-menu-item" onClick={runMenuAction(onBulkRename)} title="Rename the files and folders inside this folder">
                <Edit3 size={13} style={{ color: 'var(--text-muted)' }} />
                <span>Bulk Rename inside this folder...</span>
              </div>
            )}
            {contextMenu.item && basketMode && (
              <div
                className="context-menu-item"
                onClick={runMenuAction(onBasketDeleteFiles)}
                title="Move the real files to the Recycle Bin (only the linked items) and remove their links"
              >
                <Trash2 size={13} style={{ color: 'var(--text-muted)' }} />
                <span>Delete files (Recycle Bin)...</span>
              </div>
            )}

            <div className="context-menu-divider" />

            <div
              className="context-menu-item"
              onClick={() => {
                setContextMenu(null);
                onRefresh?.();
              }}
            >
              <RefreshCw size={13} style={{ color: 'var(--text-muted)' }} />
              <span>Refresh</span>
            </div>
            </>
            )}
          </div>
      )}

      {/* Rename Modal */}
      {showRenameModal && (
        <div className="modal-overlay" onClick={() => setShowRenameModal(null)}>
          <div className="modal-dialog" onClick={(e) => e.stopPropagation()}>
            <div className="modal-header">Rename Item</div>
            <form onSubmit={handleRenameSubmit} className="modal-body">
              <span className="modal-label">New name:</span>
              <input
                type="text"
                className="modal-input"
                value={showRenameModal.newName}
                onChange={(e) =>
                  setShowRenameModal({ ...showRenameModal, newName: e.target.value })
                }
                onFocus={(e) => {
                  // Like Explorer: select the name, not the extension, so typing replaces just the name
                  const v = e.target.value;
                  const dot = v.lastIndexOf('.');
                  const wholeName = showRenameModal.item.is_dir || isBasket(showRenameModal.item);
                  e.target.setSelectionRange(0, !wholeName && dot > 0 ? dot : v.length);
                }}
                onKeyDown={(e) => {
                  if (e.key === 'Escape') setShowRenameModal(null);
                }}
                autoFocus
              />
              <div className="modal-footer">
                <button
                  type="button"
                  className="btn-secondary"
                  onClick={() => setShowRenameModal(null)}
                >
                  Cancel
                </button>
                <button type="submit" className="btn-primary">
                  Rename
                </button>
              </div>
            </form>
          </div>
        </div>
      )}

      {/* New Shortcut Modal */}
      {showShortcutModal && (
        <div className="modal-overlay" onClick={() => setShowShortcutModal(null)}>
          <div className="modal-dialog" onClick={(e) => e.stopPropagation()}>
            <div className="modal-header">Create New Shortcut</div>
            <form onSubmit={handleCreateShortcutSubmit} className="modal-body">
              <span className="modal-label">Shortcut Name (.lnk):</span>
              <input
                type="text"
                className="modal-input"
                value={showShortcutModal.name}
                onChange={(e) =>
                  setShowShortcutModal({ ...showShortcutModal, name: e.target.value })
                }
                placeholder="e.g. MyShortcut.lnk"
                autoFocus
              />
              <span className="modal-label" style={{ marginTop: 4 }}>
                Target Path (File or Folder):
              </span>
              <input
                type="text"
                className="modal-input"
                value={showShortcutModal.targetPath}
                onChange={(e) =>
                  setShowShortcutModal({
                    ...showShortcutModal,
                    targetPath: e.target.value,
                  })
                }
                placeholder="e.g. C:\Users\Username\Documents"
              />
              <div className="modal-footer">
                <button
                  type="button"
                  className="btn-secondary"
                  onClick={() => setShowShortcutModal(null)}
                >
                  Cancel
                </button>
                <button type="submit" className="btn-primary">
                  Create Shortcut
                </button>
              </div>
            </form>
          </div>
        </div>
      )}

      {chooserItem && (
        <AppChooserDialog
          fileName={chooserItem.name}
          apps={chooserApps}
          icon={(p) => {
            const url = chooserIconOf(p);
            return url ? (
              <img src={url} width={16} height={16} style={{ flexShrink: 0, borderRadius: 2 }} />
            ) : (
              <AppWindow size={16} style={{ color: 'var(--text-muted)', flexShrink: 0 }} />
            );
          }}
          onChoose={(a) => {
            setChooserItem(null);
            openWithApp(chooserItem, a.path, a.name);
          }}
          onBrowse={() => {
            setChooserItem(null);
            browseApp(chooserItem);
          }}
          onClose={() => setChooserItem(null)}
        />
      )}
    </div>
  );
};
