import { useEffect } from "react";
import { Link, Route, Routes, useParams } from "react-router";
import { installTips } from "./tips";
import Home from "./routes/Home";
import RunView from "./routes/RunView";
import FightView from "./routes/FightView";

function Crumbs() {
  const { batch, run, fight } = useParams();
  return (
    <nav className="crumbs">
      {batch && <Link to={`/b/${encodeURIComponent(batch)}`}>{batch}</Link>}
      {run !== undefined && (
        <>
          <span className="faint">/</span>
          {fight !== undefined ? <Link to={`/b/${encodeURIComponent(batch!)}/r/${run}`}>run {run}</Link> : <span>run {run}</span>}
        </>
      )}
      {fight !== undefined && (
        <>
          <span className="faint">/</span>
          <span>fight {Number(fight) + 1}</span>
        </>
      )}
    </nav>
  );
}

function Shell({ children }: { children: React.ReactNode }) {
  return (
    <div className="app">
      <header className="topbar">
        <Link to="/" className="brand">
          sts2 runs
        </Link>
        <Crumbs />
        <div className="spacer" />
      </header>
      <div className="main">{children}</div>
    </div>
  );
}

export default function App() {
  useEffect(() => installTips(), []);
  return (
    <Routes>
      <Route path="/" element={<Shell><Home /></Shell>} />
      <Route path="/b/:batch" element={<Shell><Home /></Shell>} />
      <Route path="/b/:batch/stats/:view" element={<Shell><Home /></Shell>} />
      <Route path="/b/:batch/r/:run" element={<Shell><RunView /></Shell>} />
      <Route path="/b/:batch/r/:run/fight/:fight" element={<Shell><FightView /></Shell>} />
      <Route path="*" element={<Shell><div className="empty">Nothing here.</div></Shell>} />
    </Routes>
  );
}
