import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { AlertTriangle } from "lucide-react";
import { api, errorText } from "./api";
import { formatNumber } from "./format";
import { useTheme } from "./theme";
import type {
  DriveInfo,
  DuplicateReport,
  NodeView,
  ScanFinished,
  ScanOverview,
  ScanProgress,
  View,
} from "./types";
import { Sidebar } from "./components/Sidebar";
import { TitleBar } from "./components/TitleBar";
import { ScanBar, type ScanOptionsState } from "./components/ScanBar";
import { Overview } from "./components/Overview";
import { Explorer } from "./components/Explorer";
import { FileInsights } from "./components/FileInsights";
import { Duplicates } from "./components/Duplicates";
import { History } from "./components/History";
import { EmptyState, Notice, Panel } from "./components/Ui";

type AppView = View | "errors";

interface NoticeState {
  kind: "error" | "info";
  text: string;
}

export default function App() {
  const { theme, toggle } = useTheme();
  const [view, setView] = useState<AppView>("overview");
  const [drives, setDrives] = useState<DriveInfo[]>([]);
  const [path, setPath] = useState("");
  const [activeRoot, setActiveRoot] = useState<string | null>(null);
  const [options, setOptions] = useState<ScanOptionsState>({ followSymlinks: false, maxDepth: null });
  const [scanning, setScanning] = useState(false);
  const [progress, setProgress] = useState<ScanProgress | null>(null);
  const [overview, setOverview] = useState<ScanOverview | null>(null);
  const [nodeId, setNodeId] = useState(0);
  const [trail, setTrail] = useState<NodeView[]>([]);
  const [children, setChildren] = useState<NodeView[]>([]);
  const [duplicates, setDuplicates] = useState<DuplicateReport | null>(null);
  const [historyVersion, setHistoryVersion] = useState(0);
  const [notice, setNotice] = useState<NoticeState | null>(null);

  const notify = useCallback((kind: "error" | "info", text: string) => setNotice({ kind, text }), []);
  const reportError = useCallback((text: string) => setNotice({ kind: "error", text }), []);

  useEffect(() => {
    api.listDrives().then(setDrives).catch((error) => reportError(errorText(error)));
  }, [reportError]);

  useEffect(() => {
    const subscriptions = Promise.all([
      listen<ScanProgress>("scan-progress", (event) => setProgress(event.payload)),
      listen<ScanFinished>("scan-finished", (event) => {
        setScanning(false);
        setProgress(null);
        setOverview(event.payload.overview);
        setDuplicates(null);
        setNodeId(0);
        setHistoryVersion((version) => version + 1);
        if (event.payload.history_error) {
          reportError(event.payload.history_error);
        }
      }),
      listen<string>("scan-failed", (event) => {
        setScanning(false);
        setProgress(null);
        reportError(event.payload);
      }),
    ]);
    return () => {
      subscriptions.then((unlisten) => unlisten.forEach((fn) => fn()));
    };
  }, [reportError]);

  useEffect(() => {
    if (!overview) {
      setTrail([]);
      setChildren([]);
      return;
    }
    let active = true;
    Promise.all([api.getBreadcrumbs(nodeId), api.getChildren(nodeId)])
      .then(([crumbs, items]) => {
        if (!active) return;
        setTrail(crumbs);
        setChildren(items);
      })
      .catch((error) => {
        if (active) reportError(errorText(error));
      });
    return () => {
      active = false;
    };
  }, [overview, nodeId, reportError]);

  const startScan = useCallback(
    async (target: string) => {
      setNotice(null);
      setScanning(true);
      setProgress(null);
      setPath(target);
      setActiveRoot(drives.find((d) => d.root === target)?.root ?? null);
      setView("overview");
      try {
        await api.startScan(target, options.followSymlinks, options.maxDepth);
      } catch (error) {
        setScanning(false);
        setProgress(null);
        reportError(errorText(error));
      }
    },
    [drives, options, reportError],
  );

  const cancelScan = useCallback(async () => {
    try {
      await api.cancelScan();
    } catch (error) {
      reportError(errorText(error));
    }
  }, [reportError]);

  const openFolder = useCallback((id: number) => {
    setNodeId(id);
    setView("explorer");
  }, []);

  const scanDrive = useCallback(
    (root: string) => {
      void startScan(root);
    },
    [startScan],
  );

  const renderView = () => {
    switch (view) {
      case "overview":
        return (
          <Overview
            overview={overview}
            duplicates={duplicates}
            onOpenErrors={() => setView("errors")}
            onOpenFolder={openFolder}
            onNotice={notify}
          />
        );
      case "explorer":
        return (
          <Explorer
            trail={trail}
            children={children}
            currentId={nodeId}
            onNavigate={setNodeId}
            onError={reportError}
            hasScan={overview !== null}
          />
        );
      case "files":
        return <FileInsights overview={overview} />;
      case "duplicates":
        return (
          <Duplicates
            hasScan={overview !== null}
            report={duplicates}
            onReport={setDuplicates}
            onError={reportError}
          />
        );
      case "history":
        return (
          <History version={historyVersion} scanning={scanning} onRescan={scanDrive} onError={reportError} />
        );
      case "errors":
        return <ErrorList overview={overview} onBack={() => setView("overview")} />;
    }
  };

  return (
    <div className="app">
      <TitleBar />
      <Sidebar
        view={view === "errors" ? "overview" : view}
        onView={setView}
        drives={drives}
        scanning={scanning}
        activeRoot={activeRoot}
        onScanDrive={scanDrive}
        theme={theme}
        onToggleTheme={toggle}
      />
      <main className="main">
        <header className="topbar">
          <ScanBar
            path={path}
            onPathChange={setPath}
            scanning={scanning}
            progress={progress}
            options={options}
            onOptionsChange={setOptions}
            onStart={(target) => void startScan(target)}
            onCancel={() => void cancelScan()}
          />
        </header>
        {notice ? <Notice kind={notice.kind} text={notice.text} onClose={() => setNotice(null)} /> : null}
        <div className="content">{renderView()}</div>
      </main>
    </div>
  );
}

function ErrorList({ overview, onBack }: { overview: ScanOverview | null; onBack: () => void }) {
  if (!overview) {
    return (
      <EmptyState icon={<AlertTriangle size={40} />} title="No scan results" text="Run a scan to see access errors." />
    );
  }
  return (
    <Panel
      title="Scan errors"
      subtitle={`${formatNumber(overview.error_count)} entries could not be read. Common causes are missing permissions or files locked by the system.`}
      actions={
        <button type="button" className="ghost-button" onClick={onBack}>
          Back to overview
        </button>
      }
    >
      {overview.errors.length === 0 ? (
        <p className="muted">No errors were recorded.</p>
      ) : (
        <ul className="path-list">
          {overview.errors.map((item, index) => (
            <li key={`${item.path}-${index}`}>
              <span className="path-ellipsis mono small" title={item.path}>{item.path}</span>
              <span className="muted small">{item.message}</span>
            </li>
          ))}
        </ul>
      )}
    </Panel>
  );
}
