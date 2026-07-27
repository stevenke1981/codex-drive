import "@testing-library/jest-dom/vitest";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { App } from "./App";

describe("App shell", () => {
  afterEach(cleanup);

  it("opens the mobile navigation and navigates to Trash", () => {
    render(<App />);
    fireEvent.click(screen.getByRole("button", { name: "Open navigation" }));
    fireEvent.click(screen.getAllByRole("button", { name: "Trash" })[1]);
    expect(screen.getByRole("heading", { name: "Trash", level: 1 })).toBeInTheDocument();
    expect(screen.queryByRole("dialog", { name: "Drive navigation" })).not.toBeInTheDocument();
  });

  it("closes the mobile navigation with Escape", () => {
    render(<App />);
    const trigger = screen.getByRole("button", { name: "Open navigation" });
    fireEvent.click(trigger);
    fireEvent.keyDown(window, { key: "Escape" });
    expect(screen.queryByRole("dialog", { name: "Drive navigation" })).not.toBeInTheDocument();
    expect(trigger).toHaveFocus();
  });

  it("switches locale and theme from named controls", () => {
    render(<App />);
    fireEvent.click(screen.getByRole("button", { name: "Change language" }));
    expect(screen.getByText("繁中")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Toggle theme" }));
    expect(document.documentElement.dataset.theme).toBe("light");
  });

  it("switches the empty drive between list and grid modes", () => {
    render(<App />);
    const gridButton = screen.getByRole("button", { name: "Grid view" });
    fireEvent.click(gridButton);
    expect(gridButton).toHaveAttribute("aria-pressed", "true");
    expect(screen.getByRole("heading", { name: "No files yet" })).toBeInTheDocument();
  });
});
