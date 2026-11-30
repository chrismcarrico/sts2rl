import { useEffect, useRef, useState } from "react";
import { scaleBand, scaleLinear } from "d3-scale";

/**
 * Small charts for the batch views, following the dataviz mark specs: bars at most 24px thick
 * with 4px rounded data ends, hairline recessive grid, text in text inks, a legend whenever
 * there are two or more series, and a hover tooltip on every mark.
 */

function roundedBar(x: number, y: number, w: number, h: number, r: number, horizontal: boolean): string {
  r = Math.min(r, horizontal ? h / 2 : w / 2, horizontal ? w : h);
  if (w <= 0 || h <= 0) return "";
  if (horizontal) {
    // Square at the baseline (left), rounded at the data end (right).
    return `M${x},${y} H${x + w - r} Q${x + w},${y} ${x + w},${y + r} V${y + h - r} Q${x + w},${y + h} ${x + w - r},${y + h} H${x} Z`;
  }
  return `M${x},${y + h} V${y + r} Q${x},${y} ${x + r},${y} H${x + w - r} Q${x + w},${y} ${x + w},${y + r} V${y + h} Z`;
}

/** The width of the element `ref` is attached to, kept up to date. */
function useWidth(fallback: number): [React.RefObject<HTMLDivElement | null>, number] {
  const ref = useRef<HTMLDivElement>(null);
  const [w, setW] = useState(fallback);
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    setW(el.clientWidth || fallback);
    const ro = new ResizeObserver(([e]) => setW(e.contentRect.width || fallback));
    ro.observe(el);
    return () => ro.disconnect();
  }, [fallback]);
  return [ref, w];
}

interface Tip {
  x: number;
  y: number;
  lines: string[];
}

function Tooltip({ tip }: { tip: Tip | null }) {
  if (!tip) return null;
  return (
    <div className="tooltip" style={{ left: tip.x + 12, top: tip.y - 8 }}>
      {tip.lines.map((l, i) => (
        <div key={i} className={i === 0 ? "" : "dim"}>
          {i === 0 ? <b>{l}</b> : l}
        </div>
      ))}
    </div>
  );
}

/** Horizontal bars, one series: a label, a bar, the value at its tip. */
export function HBars({ rows, max, format }: { rows: { label: string; value: number; tip: string[]; faint?: boolean }[]; max?: number; format: (v: number) => string }) {
  const [tip, setTip] = useState<Tip | null>(null);
  const [ref, width] = useWidth(420);
  const LABEL = 110;
  const ROW = 26;
  const top = max ?? Math.max(1e-9, ...rows.map((r) => r.value));
  const x = scaleLinear().domain([0, top]).range([0, width - LABEL - 56]);
  return (
    <div className="chart-wrap" ref={ref}>
      <svg className="chart" width={width} height={rows.length * ROW + 4}>
        {rows.map((r, i) => {
          const y = i * ROW + 4;
          return (
            <g key={r.label} onMouseMove={(e) => setTip({ x: e.nativeEvent.offsetX, y: e.nativeEvent.offsetY, lines: r.tip })} onMouseLeave={() => setTip(null)}>
              <rect x={0} y={y - 2} width={width} height={ROW} fill="transparent" />
              <text x={0} y={y + 13}>
                {r.label}
              </text>
              <path className="bar" d={roundedBar(LABEL, y + 3, Math.max(1, x(r.value)), 14, 4, true)} fill="var(--series-1)" opacity={r.faint ? 0.4 : 1} />
              <text x={LABEL + x(r.value) + 6} y={y + 13} style={{ fill: "var(--ink)" }} className="num">
                {format(r.value)}
              </text>
            </g>
          );
        })}
      </svg>
      <Tooltip tip={tip} />
    </div>
  );
}

/** Stacked columns over a numeric x (floors): one column per x, segments in series order. */
export function StackedColumns({
  xs,
  series,
  height = 150,
  xLabel,
}: {
  xs: number[];
  series: { name: string; color: string; values: number[] }[];
  height?: number;
  xLabel: string;
}) {
  const [tip, setTip] = useState<Tip | null>(null);
  const [ref, width] = useWidth(600);
  const LEFT = 34;
  const BOTTOM = 18;
  const totals = xs.map((_, i) => series.reduce((s, se) => s + se.values[i], 0));
  const y = scaleLinear()
    .domain([0, Math.max(1, ...totals)])
    .nice()
    .range([height - BOTTOM, 6]);
  const x = scaleBand<number>().domain(xs).range([LEFT, width - 4]).paddingInner(0.25);
  const bw = Math.min(24, x.bandwidth());
  const ticks = y.ticks(3);
  const every = Math.max(1, Math.ceil(xs.length / 16));
  return (
    <div className="chart-wrap" ref={ref}>
      {series.length > 1 && (
        <div className="legend">
          {series.map((s) => (
            <span key={s.name}>
              <i style={{ background: s.color }} />
              {s.name}
            </span>
          ))}
        </div>
      )}
      <svg className="chart" width={width} height={height}>
        {ticks.map((t) => (
          <g key={t}>
            <line className="gridline" x1={LEFT} x2={width} y1={y(t)} y2={y(t)} />
            <text x={LEFT - 6} y={y(t) + 4} textAnchor="end" className="num">
              {t}
            </text>
          </g>
        ))}
        {xs.map((xv, i) => {
          let acc = 0;
          const cx = (x(xv) ?? 0) + (x.bandwidth() - bw) / 2;
          const segs = series.map((s, k) => {
            const v = s.values[i];
            const y0 = y(acc);
            acc += v;
            const y1 = y(acc);
            const last = series.slice(k + 1).every((t) => t.values[i] === 0);
            // A 2px surface gap between stacked segments.
            const h = Math.max(0, y0 - y1 - (k > 0 && v > 0 ? 2 : 0));
            return v > 0 ? <path key={s.name} d={last ? roundedBar(cx, y1, bw, h, 4, false) : `M${cx},${y1} h${bw} v${h} h${-bw} Z`} fill={s.color} /> : null;
          });
          return (
            <g
              key={xv}
              onMouseMove={(e) => setTip({ x: e.nativeEvent.offsetX, y: e.nativeEvent.offsetY, lines: [`${xLabel} ${xv}`, ...series.map((s) => `${s.name}: ${s.values[i]}`)] })}
              onMouseLeave={() => setTip(null)}
            >
              <rect x={x(xv)} y={0} width={x.bandwidth()} height={height - BOTTOM} fill="transparent" />
              {segs}
              {i % every === 0 && (
                <text x={cx + bw / 2} y={height - 4} textAnchor="middle" className="num">
                  {xv}
                </text>
              )}
            </g>
          );
        })}
        <line className="axis" x1={LEFT} x2={width} y1={y(0)} y2={y(0)} />
      </svg>
      <Tooltip tip={tip} />
    </div>
  );
}

/** 100% stacked horizontal bars: the share of each choice per group, labelled where they fit. */
export function ShareBars({ groups, series, minN = 0 }: { groups: { label: string; values: number[] }[]; series: { name: string; color: string; ink?: string }[]; minN?: number }) {
  const [tip, setTip] = useState<Tip | null>(null);
  const [ref, width] = useWidth(520);
  const LABEL = 92;
  const ROW = 30;
  const inner = width - LABEL - 44;
  return (
    <div className="chart-wrap" ref={ref}>
      <div className="legend">
        {series.map((s) => (
          <span key={s.name}>
            <i style={{ background: s.color }} />
            {s.name}
          </span>
        ))}
      </div>
      <svg className="chart" width={width} height={groups.length * ROW + 4}>
        {groups.map((g, gi) => {
          const total = g.values.reduce((a, b) => a + b, 0);
          const y = gi * ROW + 4;
          let acc = 0;
          return (
            <g
              key={g.label}
              opacity={total < minN ? 0.4 : 1}
              onMouseMove={(e) =>
                setTip({ x: e.nativeEvent.offsetX, y: e.nativeEvent.offsetY, lines: [g.label, ...series.map((s, k) => `${s.name}: ${g.values[k]} (${total ? Math.round((100 * g.values[k]) / total) : 0}%)`)] })
              }
              onMouseLeave={() => setTip(null)}
            >
              <text x={0} y={y + 15}>
                {g.label}
              </text>
              {total > 0 &&
                g.values.map((v, k) => {
                  const w = (inner * v) / total;
                  const x0 = LABEL + (inner * acc) / total;
                  acc += v;
                  if (v === 0) return null;
                  const pct = Math.round((100 * v) / total);
                  return (
                    <g key={k}>
                      <rect x={x0 + (k > 0 ? 1 : 0)} y={y + 2} width={Math.max(0, w - (k > 0 ? 2 : 0))} height={20} rx={k === 0 || acc === total ? 4 : 0} fill={series[k].color} />
                      {w > 34 && (
                        <text x={x0 + w / 2} y={y + 16} textAnchor="middle" style={{ fill: series[k].ink ?? "#fff", fontWeight: 600 }}>
                          {pct}%
                        </text>
                      )}
                    </g>
                  );
                })}
              <text x={LABEL + inner + 6} y={y + 16} className="num">
                n {total}
              </text>
            </g>
          );
        })}
      </svg>
      <Tooltip tip={tip} />
    </div>
  );
}
