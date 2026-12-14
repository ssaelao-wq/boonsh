import { ReactNode, useEffect, useMemo, useState } from 'react';
import { FolderSearch } from 'lucide-react';

export interface ChooserApp {
  path: string;
  name: string;
  recommended: boolean;
}

// "Open with > Choose App...": a pop-up with every program Windows lists for the file type, a search box and a
// scrolling list (a hover flyout cannot scroll). Double-click or Open runs it; Browse... picks any .exe.
export function AppChooserDialog({
  fileName,
  apps,
  icon,
  onChoose,
  onBrowse,
  onClose,
}: {
  fileName: string;
  apps: ChooserApp[] | null; // null = still loading
  icon: (path: string) => ReactNode;
  onChoose: (app: ChooserApp) => void;
  onBrowse: () => void;
  onClose: () => void;
}) {
  const [filter, setFilter] = useState('');
  const [picked, setPicked] = useState<string | null>(null);

  const shown = useMemo(() => {
    const q = filter.trim().toLowerCase();
    const all = (apps ?? []).filter((a) => !q || a.name.toLowerCase().includes(q));
    return [...all.filter((a) => a.recommended), ...all.filter((a) => !a.recommended)];
  }, [apps, filter]);
  const current = shown.find((a) => a.path === picked) ?? null;

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        e.preventDefault();
        e.stopPropagation();
        onClose();
      } else if (e.key === 'Enter' && current) {
        e.preventDefault();
        e.stopPropagation();
        onChoose(current);
      }
    };
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  });

  const row = (a: ChooserApp) => (
    <div
      key={a.path}
      className={`app-chooser-row ${a.path === picked ? 'selected' : ''}`}
      title={a.path}
      onClick={() => setPicked(a.path)}
      onDoubleClick={() => onChoose(a)}
    >
      {icon(a.path)}
      <span>{a.name}</span>
    </div>
  );
  const recommended = shown.filter((a) => a.recommended);
  const others = shown.filter((a) => !a.recommended);

  return (
    <div className="modal-overlay" onClick={(e) => e.stopPropagation()} onContextMenu={(e) => e.stopPropagation()}>
      <div className="modal-dialog app-chooser-dialog" role="dialog" aria-label="Choose an app">
        <div className="modal-header">Open "{fileName}" with</div>
        <div className="modal-body">
          <input
            className="modal-input"
            placeholder="Search programs..."
            value={filter}
            onChange={(e) => setFilter(e.target.value)}
            autoFocus
            spellCheck={false}
          />
          <div className="app-chooser-list">
            {apps === null && <div className="app-picker-empty">Looking for programs...</div>}
            {apps !== null && shown.length === 0 && (
              <div className="app-picker-empty">{filter ? 'No program matches.' : 'None found. Use Browse...'}</div>
            )}
            {recommended.length > 0 && <div className="app-picker-heading">Recommended</div>}
            {recommended.map(row)}
            {others.length > 0 && <div className="app-picker-heading">Other programs</div>}
            {others.map(row)}
          </div>
        </div>
        <div className="modal-footer" style={{ justifyContent: 'space-between' }}>
          <button onClick={onBrowse} title="Pick a program (.exe) from a file dialog">
            <FolderSearch size={13} style={{ verticalAlign: '-2px', marginRight: 6 }} />
            Browse...
          </button>
          <span style={{ display: 'flex', gap: 8 }}>
            <button onClick={onClose}>Cancel</button>
            <button disabled={!current} onClick={() => current && onChoose(current)}>
              Open
            </button>
          </span>
        </div>
      </div>
    </div>
  );
}
