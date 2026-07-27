import { CheckCircle2, ChevronDown, CircleAlert, Pause, Play, RotateCcw, UploadCloud, X } from "lucide-react";
import { useState } from "react";

export type UploadStatus = "queued" | "uploading" | "paused" | "failed" | "completed";

export interface UploadTask {
  id: string;
  name: string;
  size: number;
  uploadedBytes: number;
  status: UploadStatus;
  error?: string;
}

interface UploadQueueProps {
  tasks: UploadTask[];
  onPause: (id: string) => void;
  onResume: (id: string) => void;
  onRetry: (id: string) => void;
  onCancel: (id: string) => void;
  onClearCompleted: () => void;
}

const statusLabel: Record<UploadStatus, string> = {
  queued: "Queued",
  uploading: "Uploading",
  paused: "Paused",
  failed: "Failed",
  completed: "Completed",
};

function percent(task: UploadTask) {
  return task.size === 0 ? 0 : Math.min(100, Math.round((task.uploadedBytes / task.size) * 100));
}

export function UploadQueue({ tasks, onPause, onResume, onRetry, onCancel, onClearCompleted }: UploadQueueProps) {
  const [isCollapsed, setIsCollapsed] = useState(false);
  const active = tasks.filter((task) => task.status === "uploading").length;
  const complete = tasks.filter((task) => task.status === "completed").length;
  const totalSize = tasks.reduce((sum, task) => sum + task.size, 0);
  const totalUploaded = tasks.reduce((sum, task) => sum + task.uploadedBytes, 0);
  const overallPercent = totalSize === 0 ? 0 : Math.round((totalUploaded / totalSize) * 100);

  return <aside className="upload-queue" aria-label="Upload queue"><header><span><UploadCloud size={17} />Upload queue</span><small>{active} active · {tasks.length} total</small><button type="button" className="queue-collapse" aria-label={isCollapsed ? "Expand upload queue" : "Collapse upload queue"} aria-expanded={!isCollapsed} onClick={() => setIsCollapsed(!isCollapsed)}><ChevronDown size={16} /></button></header>{!isCollapsed && <><div className="queue-total"><span>Overall progress</span><b>{overallPercent}%</b><div className="progress" aria-label={`Overall upload progress ${overallPercent}%`}><i style={{ width: `${overallPercent}%` }} /></div></div>{tasks.length === 0 ? <p className="queue-empty">Files selected for upload will appear here.</p> : <div className="queue-items">{tasks.map((task) => <article className="upload-item" key={task.id}><div className="upload-heading"><div><b>{task.name}</b><small>{statusLabel[task.status]} · {percent(task)}%</small></div>{task.status === "completed" ? <CheckCircle2 className="success" size={18} aria-label="Completed" /> : task.status === "failed" ? <CircleAlert className="failure" size={18} aria-label="Failed" /> : null}</div><div className="progress" aria-label={`${task.name} ${percent(task)}%`}><i style={{ width: `${percent(task)}%` }} /></div>{task.error && <p className="upload-error">{task.error}</p>}<div className="upload-controls">{task.status === "uploading" && <button type="button" aria-label={`Pause ${task.name}`} onClick={() => onPause(task.id)}><Pause size={15} />Pause</button>}{(task.status === "paused" || task.status === "queued") && <button type="button" aria-label={`Resume ${task.name}`} onClick={() => onResume(task.id)}><Play size={15} />Resume</button>}{task.status === "failed" && <button type="button" aria-label={`Retry ${task.name}`} onClick={() => onRetry(task.id)}><RotateCcw size={15} />Retry</button>}{task.status !== "completed" && <button type="button" aria-label={`Cancel ${task.name}`} onClick={() => onCancel(task.id)}><X size={15} />Cancel</button>}</div></article>)}</div>}{complete > 0 && <button className="clear-completed" type="button" onClick={onClearCompleted}>Clear completed ({complete})</button>}</>}</aside>;
}
