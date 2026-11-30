import type { ActMap, Floor } from "../schema.gen";
import { roomGlyph, roomName } from "../derive/names";
import { hasIcon, IconAt } from "./Icon";

const DX = 46;
const DY = 34;
const PAD = 18;

const ROOM_VAR: Record<string, string> = {
  Elite: "--room-elite",
  Boss: "--room-boss",
  RestSite: "--room-rest",
  Shop: "--room-shop",
  Treasure: "--room-treasure",
  Unknown: "--room-unknown",
  Event: "--room-unknown",
  Ancient: "--room-ancient",
  Monster: "--room-monster",
};

/** The act's map: boss at the top, start at the bottom, the path taken drawn bold. */
export default function MapView({ act, floors, selected, onSelect }: { act: ActMap; floors: Floor[]; selected: number; onSelect: (i: number) => void }) {
  const maxCol = Math.max(...act.points.map((p) => p.col));
  const maxRow = Math.max(...act.points.map((p) => p.row));
  const x = (col: number) => PAD + col * DX;
  const y = (row: number) => PAD + (maxRow - row) * DY;
  const key = (c: number, r: number) => `${c},${r}`;
  // Map point -> the floor it was (this act's floors reached by travelling).
  const floorAt = new Map<string, number>();
  floors.forEach((f, i) => {
    if (f.act === act.act && f.coord) floorAt.set(key(f.coord[0], f.coord[1]), i);
  });
  const taken = new Set<string>();
  for (let i = 0; i + 1 < act.path.length; i++) {
    const a = act.path[i];
    const b = act.path[i + 1];
    taken.add(`${key(a.col, a.row)}>${key(b.col, b.row)}`);
  }
  const w = PAD * 2 + maxCol * DX;
  const h = PAD * 2 + maxRow * DY;
  return (
    <svg className="map" width={w + 18} height={h} role="img" aria-label={`Act ${act.act} map`}>
      {act.points.flatMap((p, i) =>
        p.children.map((ci) => {
          const c = act.points[ci];
          const t = taken.has(`${key(p.col, p.row)}>${key(c.col, c.row)}`);
          return <line key={`${i}-${ci}`} className={`edge${t ? " taken" : ""}`} x1={x(p.col)} y1={y(p.row)} x2={x(c.col)} y2={y(c.row)} />;
        }),
      )}
      {act.points.map((p, i) => {
        const fi = floorAt.get(key(p.col, p.row));
        const f = fi === undefined ? undefined : floors[fi];
        // A visited `?` shows what it turned out to be.
        const room = f && p.ty === "Unknown" ? f.room : p.ty;
        const boss = i === act.boss || i === act.second_boss;
        const cls = ["node", f ? "visited" : "unvisited", fi === selected ? "selected" : ""].join(" ");
        const label = `${roomName(room)}${p.ty === "Unknown" && f ? " (? room)" : ""}${f ? ` · floor ${f.floor}` : ""}`;
        return (
          <g key={i} className={cls} onClick={() => fi !== undefined && onSelect(fi)} style={{ cursor: fi === undefined ? "default" : "pointer" }}>
            <title>{label}</title>
            <circle cx={x(p.col)} cy={y(p.row)} r={boss ? 13 : 10} />
            {hasIcon(room) ? (
              <g className="glyph" style={fi === selected ? undefined : { color: `var(${ROOM_VAR[room] ?? "--ink-2"})` }}>
                <IconAt name={room} x={x(p.col)} y={y(p.row)} size={boss ? 16 : 13} />
              </g>
            ) : (
              <text x={x(p.col)} y={y(p.row)} style={fi === selected ? undefined : { fill: `var(${ROOM_VAR[room] ?? "--ink-2"})` }}>
                {roomGlyph(room)}
              </text>
            )}
            {f && (
              <text className="floor-num" x={x(p.col) + (boss ? 17 : 14)} y={y(p.row)} style={{ textAnchor: "start" }}>
                {f.floor}
              </text>
            )}
          </g>
        );
      })}
    </svg>
  );
}
