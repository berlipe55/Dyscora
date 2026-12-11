import { useEffect, useState } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { Maximize2, Minimize2, Minus, X } from "lucide-react";

const appWindow = getCurrentWindow();

export function TitleBar() {
  const [maximized, setMaximized] = useState(false);

  useEffect(() => {
    let active = true;
    const refresh = () => {
      appWindow
        .isMaximized()
        .then((value) => {
          if (active) setMaximized(value);
        })
        .catch(() => undefined);
    };
    refresh();
    const unlisten = appWindow.onResized(refresh);
    return () => {
      active = false;
      unlisten.then((fn) => fn()).catch(() => undefined);
    };
  }, []);

  return (
    <header className="titlebar" data-tauri-drag-region>
      <div className="traffic-lights">
        <button
          type="button"
          className="traffic traffic-close"
          title="Close"
          aria-label="Close window"
          onClick={() => void appWindow.close()}
        >
          <X size={8} strokeWidth={3} />
        </button>
        <button
          type="button"
          className="traffic traffic-minimize"
          title="Minimize"
          aria-label="Minimize window"
          onClick={() => void appWindow.minimize()}
        >
          <Minus size={8} strokeWidth={3} />
        </button>
        <button
          type="button"
          className="traffic traffic-maximize"
          title={maximized ? "Restore" : "Maximize"}
          aria-label={maximized ? "Restore window" : "Maximize window"}
          onClick={() => void appWindow.toggleMaximize()}
        >
          {maximized ? <Minimize2 size={8} strokeWidth={3} /> : <Maximize2 size={8} strokeWidth={3} />}
        </button>
      </div>
      <div className="titlebar-title" data-tauri-drag-region>
        Dyscora
      </div>
      <div className="titlebar-spacer" data-tauri-drag-region />
    </header>
  );
}
