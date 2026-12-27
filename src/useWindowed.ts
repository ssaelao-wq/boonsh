import { useCallback, useEffect, useLayoutEffect, useRef, useState } from 'react';

// Windowing for the file panel's three views: with thousands of items only the ones in (or just outside) the
// view are in the page, and empty space of the right height stands in for the rest. Rows / cards are measured
// from what is drawn, so no fixed size is assumed. shortcut: a Details list with group headers is not windowed
// (headers have another height and must stay in the page to stick); upgrade by measuring them separately.

/** Below this many items everything is drawn, as before. */
export const WINDOW_MIN = 150;
const BUFFER_ROWS = 6;

export interface WindowRange {
  first: number; // index of the first item to draw
  last: number; // one past the last
  padTop: number; // height of the empty space standing in for the rows above
  padBottom: number;
}

/** Pure part: which items to draw. `rel` = how far the scroll position is past the start of the first row. */
export function windowRange(count: number, cols: number, pitch: number, rel: number, viewH: number, gap = 0): WindowRange {
  const totalRows = Math.ceil(count / cols);
  const top = Math.max(0, rel);
  const firstRow = Math.min(totalRows, Math.max(0, Math.floor(top / pitch) - BUFFER_ROWS));
  const lastRow = Math.min(totalRows, Math.max(firstRow, Math.ceil((top + viewH) / pitch) + BUFFER_ROWS));
  // in a grid the gap between rows also surrounds the spacer, so the spacer is one gap shorter
  const pad = (rows: number) => (rows > 0 ? Math.max(0, rows * pitch - gap) : 0);
  return { first: firstRow * cols, last: Math.min(count, lastRow * cols), padTop: pad(firstRow), padBottom: pad(totalRows - lastRow) };
}

const START: WindowRange = { first: 0, last: 80, padTop: 0, padBottom: 0 };

/**
 * `scrollRef` goes on the element that scrolls, `contentRef` on the one whose children are the items (a
 * `tbody` or a CSS grid). Spacer children must carry `data-spacer`. `resetKey` changes when the view does.
 */
export function useWindowed(count: number, enabled: boolean, resetKey: string) {
  const scrollRef = useRef<HTMLDivElement | null>(null);
  const contentRef = useRef<HTMLElement | null>(null);
  const [range, setRange] = useState<WindowRange>(START);
  const pitchRef = useRef(0);
  const keyRef = useRef(resetKey);

  const update = useCallback(() => {
    const sc = scrollRef.current;
    const ct = contentRef.current;
    if (!enabled || !sc || !ct) return;
    const kids = Array.from(ct.children).filter((k) => !(k as HTMLElement).dataset.spacer) as HTMLElement[];
    const cs = getComputedStyle(ct);
    const isGrid = cs.display === 'grid';
    const cols = isGrid ? Math.max(1, cs.gridTemplateColumns.split(' ').length) : 1;
    const gap = isGrid ? parseFloat(cs.rowGap) || 0 : 0;
    const rowsDrawn = Math.ceil(kids.length / cols);
    let pitch = pitchRef.current;
    if (kids.length > 0) {
      // the distance over all drawn rows averages out fractional heights; grid cards use offsetTop (layout:
      // a hovered card is lifted by a transform, which a bounding box would include)
      const topOf = (k: HTMLElement) => (isGrid ? k.offsetTop : k.getBoundingClientRect().top);
      const p =
        rowsDrawn > 1
          ? (topOf(kids[cols * (rowsDrawn - 1)]) - topOf(kids[0])) / (rowsDrawn - 1)
          : kids[0].getBoundingClientRect().height + gap;
      // kept once measured: sub-pixel differences between passes could otherwise flip the range back and forth
      if (p > 0 && (pitch === 0 || Math.abs(p - pitch) > 0.5)) pitch = p;
    }
    if (pitch <= 0) return;
    pitchRef.current = pitch;
    // where the first row starts inside the scrolled content (when the items' parent is the scroller itself,
    // its own box does not move with the scroll position)
    const inside = sc === ct ? 0 : ct.getBoundingClientRect().top - sc.getBoundingClientRect().top + sc.scrollTop;
    const origin = inside + (parseFloat(cs.paddingTop) || 0);
    const next = windowRange(count, cols, pitch, sc.scrollTop - origin, sc.clientHeight, gap);
    setRange((r) => (r.first === next.first && r.last === next.last && r.padTop === next.padTop && r.padBottom === next.padBottom ? r : next));
  }, [enabled, count]);

  // every change of what is drawn is measured again, so the first pass (80 items) grows to fill the view
  useLayoutEffect(() => {
    if (keyRef.current !== resetKey) {
      keyRef.current = resetKey;
      pitchRef.current = 0; // another view: measure again
    }
    update();
  }, [update, resetKey, range.first, range.last]);

  useEffect(() => {
    const sc = scrollRef.current;
    if (!enabled || !sc) return;
    let frame = 0;
    const onScroll = () => {
      if (!frame) frame = requestAnimationFrame(() => ((frame = 0), update()));
    };
    sc.addEventListener('scroll', onScroll, { passive: true });
    const ro = new ResizeObserver(onScroll);
    ro.observe(sc);
    return () => {
      sc.removeEventListener('scroll', onScroll);
      ro.disconnect();
      if (frame) cancelAnimationFrame(frame);
    };
  }, [enabled, update, resetKey]);

  const all: WindowRange = { first: 0, last: count, padTop: 0, padBottom: 0 };
  return { scrollRef, contentRef, range: enabled ? { ...range, last: Math.min(range.last, count) } : all };
}
