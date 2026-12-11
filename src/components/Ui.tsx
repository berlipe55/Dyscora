import type { ReactNode } from "react";
import { X } from "lucide-react";

export function Panel({
  title,
  subtitle,
  actions,
  children,
  className = "",
}: {
  title: string;
  subtitle?: string;
  actions?: ReactNode;
  children: ReactNode;
  className?: string;
}) {
  return (
    <section className={`panel ${className}`}>
      <header className="panel-header">
        <div>
          <h2>{title}</h2>
          {subtitle ? <p className="muted">{subtitle}</p> : null}
        </div>
        {actions ? <div className="panel-actions">{actions}</div> : null}
      </header>
      {children}
    </section>
  );
}

export function StatCard({ label, value, hint }: { label: string; value: string; hint?: string }) {
  return (
    <div className="stat-card">
      <span className="stat-label">{label}</span>
      <span className="stat-value">{value}</span>
      {hint ? <span className="stat-hint">{hint}</span> : null}
    </div>
  );
}

export function Bar({ percent, color }: { percent: number; color: string }) {
  const width = Math.max(0, Math.min(100, percent));
  return (
    <div className="bar">
      <div className="bar-fill" style={{ width: `${width}%`, background: color }} />
    </div>
  );
}

export function EmptyState({ icon, title, text }: { icon: ReactNode; title: string; text: string }) {
  return (
    <div className="empty-state">
      <div className="empty-icon">{icon}</div>
      <h3>{title}</h3>
      <p className="muted">{text}</p>
    </div>
  );
}

export function Notice({
  kind,
  text,
  onClose,
}: {
  kind: "error" | "info";
  text: string;
  onClose: () => void;
}) {
  return (
    <div className={`notice notice-${kind}`} role="status">
      <span>{text}</span>
      <button className="icon-button" onClick={onClose} aria-label="Dismiss message" type="button">
        <X size={16} />
      </button>
    </div>
  );
}
