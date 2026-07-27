import "@testing-library/jest-dom/vitest";
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { FileList } from "./FileList";

describe("FileList", () => {
  afterEach(cleanup);
  const item = { id: "node-1", name: "design.pdf", kind: "file" as const, mimeType: "application/pdf", size: 1048576, uploadedAt: "2026-07-27", modifiedAt: "2026-07-27" };
  it("renders a loading and an error state distinctly", () => {
    const { rerender } = render(<FileList items={[]} viewMode="list" state="loading" />);
    expect(screen.getByRole("heading", { name: "Loading files" })).toBeInTheDocument();
    rerender(<FileList items={[]} viewMode="list" state="error" />);
    expect(screen.getByRole("heading", { name: "Could not load files" })).toBeInTheDocument();
  });
  it("renders live nodes in list and grid modes", () => {
    const { rerender } = render(<FileList items={[item]} viewMode="list" />);
    expect(screen.getByRole("table")).toHaveTextContent("design.pdf");
    rerender(<FileList items={[item]} viewMode="grid" />);
    expect(screen.getByRole("region", { name: "Files grid" })).toHaveTextContent("design.pdf");
  });
});
