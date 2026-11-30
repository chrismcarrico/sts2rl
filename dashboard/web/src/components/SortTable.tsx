import { useMemo, useState } from "react";

export interface Column<R> {
  key: string;
  label: string;
  title?: string;
  right?: boolean;
  /** The value sorted on (defaults to `row[key]`). */
  value?: (r: R) => number | string | null | undefined;
  render?: (r: R) => React.ReactNode;
}

/** A table sorted in the browser by clicking headers; nulls sort last either way. */
export default function SortTable<R>({
  rows,
  cols,
  initial,
  rowKey,
  onRow,
  limit = 400,
}: {
  rows: R[];
  cols: Column<R>[];
  initial: { key: string; desc: boolean };
  rowKey: (r: R) => string;
  onRow?: (r: R) => void;
  limit?: number;
}) {
  const [sort, setSort] = useState(initial);
  const [all, setAll] = useState(false);
  const col = cols.find((c) => c.key === sort.key) ?? cols[0];
  const val = (r: R) => (col.value ? col.value(r) : (r as Record<string, unknown>)[col.key]) as number | string | null | undefined;
  const sorted = useMemo(() => {
    const out = [...rows];
    out.sort((a, b) => {
      const x = val(a);
      const y = val(b);
      if (x == null && y == null) return 0;
      if (x == null) return 1;
      if (y == null) return -1;
      const c = typeof x === "number" && typeof y === "number" ? x - y : String(x).localeCompare(String(y));
      return sort.desc ? -c : c;
    });
    return out;
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [rows, sort]);
  const shown = all ? sorted : sorted.slice(0, limit);
  return (
    <>
      <table className="grid">
        <thead>
          <tr>
            {cols.map((c) => (
              <th
                key={c.key}
                className={c.right ? "r" : ""}
                title={c.title}
                aria-sort={sort.key === c.key ? (sort.desc ? "descending" : "ascending") : undefined}
                onClick={() => setSort({ key: c.key, desc: sort.key === c.key ? !sort.desc : c.right ?? false })}
              >
                {c.label}
                {sort.key === c.key ? (sort.desc ? " ↓" : " ↑") : ""}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {shown.map((r) => (
            <tr key={rowKey(r)} data-action={onRow ? "" : undefined} onClick={onRow ? () => onRow(r) : undefined} style={onRow ? undefined : { cursor: "default" }}>
              {cols.map((c) => (
                <td key={c.key} className={c.right ? "r" : ""}>
                  {c.render ? c.render(r) : String((r as Record<string, unknown>)[c.key] ?? "")}
                </td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
      {sorted.length > limit && (
        <button className="linkish" style={{ marginTop: 8 }} onClick={() => setAll(!all)}>
          {all ? "Show fewer" : `Show all ${sorted.length}`}
        </button>
      )}
    </>
  );
}
