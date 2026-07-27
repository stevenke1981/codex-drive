import { File, Folder } from "lucide-react";

export interface DriveNode {
  id: string;
  name: string;
  kind: "file" | "folder";
  mimeType?: string;
  size: number;
  uploadedAt: string;
  modifiedAt: string;
}

export type ViewMode = "list" | "grid";

interface FileListProps {
  items: DriveNode[];
  viewMode: ViewMode;
  state?: "loading" | "ready" | "error";
}

function formatSize(bytes: number) {
  if (bytes === 0) return "—";
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export function FileList({ items, viewMode, state = "ready" }: FileListProps) {
  if (state === "loading") return <section className="file-empty" aria-live="polite"><h2>Loading files</h2><p>Fetching the current folder from the workspace API.</p></section>;
  if (state === "error") return <section className="file-empty" aria-live="assertive"><h2>Could not load files</h2><p>Check the API connection and try again.</p></section>;
  if (items.length === 0) {
    return <section className="file-empty" aria-live="polite"><Folder size={27} aria-hidden="true" /><h2>No files yet</h2><p>Create a folder or upload files after the workspace API is connected.</p></section>;
  }

  if (viewMode === "grid") {
    return <section className="file-grid" aria-label="Files grid">{items.map((item) => <article className="file-card" key={item.id}><span className={`file-icon ${item.kind}`} aria-hidden="true">{item.kind === "folder" ? <Folder size={20} /> : <File size={20} />}</span><b>{item.name}</b><small>{item.kind === "folder" ? "Folder" : formatSize(item.size)}</small></article>)}</section>;
  }

  return <div className="table-wrap"><table><thead><tr><th scope="col"><span className="sr-only">Select</span><input aria-label="Select all files" type="checkbox" /></th><th scope="col">Name</th><th scope="col">Type</th><th scope="col">Size</th><th scope="col">Uploaded</th><th scope="col">Modified</th></tr></thead><tbody>{items.map((item) => <tr key={item.id}><td><input aria-label={`Select ${item.name}`} type="checkbox" /></td><td><span className={`file-icon ${item.kind}`} aria-hidden="true">{item.kind === "folder" ? <Folder size={16} /> : <File size={16} />}</span>{item.name}</td><td>{item.kind === "folder" ? "Folder" : item.mimeType ?? "File"}</td><td>{item.kind === "folder" ? "—" : formatSize(item.size)}</td><td>{item.uploadedAt}</td><td>{item.modifiedAt}</td></tr>)}</tbody></table></div>;
}
