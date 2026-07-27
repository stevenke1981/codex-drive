import "@testing-library/jest-dom/vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { UploadQueue, type UploadTask } from "./UploadQueue";

const task: UploadTask = { id: "upload-1", name: "report.pdf", size: 100, uploadedBytes: 40, status: "uploading" };

describe("UploadQueue", () => {
  afterEach(cleanup);

  it("exposes pause and cancel actions for an uploading task", () => {
    const onPause = vi.fn();
    const onCancel = vi.fn();
    render(<UploadQueue tasks={[task]} onPause={onPause} onResume={vi.fn()} onRetry={vi.fn()} onCancel={onCancel} onClearCompleted={vi.fn()} />);
    fireEvent.click(screen.getByRole("button", { name: "Pause report.pdf" }));
    fireEvent.click(screen.getByRole("button", { name: "Cancel report.pdf" }));
    expect(onPause).toHaveBeenCalledWith("upload-1");
    expect(onCancel).toHaveBeenCalledWith("upload-1");
  });

  it("exposes retry for a failed task and completed cleanup", () => {
    const onRetry = vi.fn();
    const onClearCompleted = vi.fn();
    render(<UploadQueue tasks={[{ ...task, status: "failed", error: "Network unavailable" }, { ...task, id: "upload-2", status: "completed", uploadedBytes: 100 }]} onPause={vi.fn()} onResume={vi.fn()} onRetry={onRetry} onCancel={vi.fn()} onClearCompleted={onClearCompleted} />);
    fireEvent.click(screen.getByRole("button", { name: "Retry report.pdf" }));
    fireEvent.click(screen.getByRole("button", { name: "Clear completed (1)" }));
    expect(onRetry).toHaveBeenCalledWith("upload-1");
    expect(onClearCompleted).toHaveBeenCalledOnce();
  });

  it("collapses and expands the queue", () => {
    render(<UploadQueue tasks={[task]} onPause={vi.fn()} onResume={vi.fn()} onRetry={vi.fn()} onCancel={vi.fn()} onClearCompleted={vi.fn()} />);
    fireEvent.click(screen.getByRole("button", { name: "Collapse upload queue" }));
    expect(screen.queryByRole("button", { name: "Pause report.pdf" })).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Expand upload queue" }));
    expect(screen.getByRole("button", { name: "Pause report.pdf" })).toBeInTheDocument();
  });
});
