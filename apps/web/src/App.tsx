import { useEffect, useRef, useState, type RefObject } from "react";
import {
  ChevronDown,
  FolderPlus,
  HardDrive,
  Languages,
  LayoutGrid,
  List,
  Menu,
  Moon,
  Search,
  ShieldCheck,
  Sun,
  Trash2,
  UploadCloud,
  X,
} from "lucide-react";
import { FileList, type ViewMode } from "./FileList";
import { UploadQueue, type UploadTask } from "./UploadQueue";

type Section = "drive" | "trash" | "mcp";

const sectionCopy: Record<Section, { title: string; description: string }> = {
  drive: { title: "My Drive", description: "Files and folders in your workspace appear here." },
  trash: { title: "Trash", description: "Deleted items can be restored until they are permanently removed." },
  mcp: { title: "Codex MCP", description: "Manage read-only Codex access tokens and folder boundaries." },
};

interface NavigationProps {
  activeSection: Section;
  onNavigate: (section: Section) => void;
  onNewFolder: () => void;
}

function Navigation({ activeSection, onNavigate, onNewFolder }: NavigationProps) {
  return (
    <>
      <div className="brand"><div className="logo" aria-hidden="true">△</div><span>Codex Drive</span></div>
      <button className="primary wide" type="button" disabled onClick={onNewFolder}><FolderPlus size={17} />New folder</button>
      <nav aria-label="Drive navigation">
        <button className={`nav ${activeSection === "drive" ? "active" : ""}`} type="button" aria-current={activeSection === "drive" ? "page" : undefined} onClick={() => onNavigate("drive")}><HardDrive size={17} />My Drive</button>
        <button className={`nav ${activeSection === "trash" ? "active" : ""}`} type="button" aria-current={activeSection === "trash" ? "page" : undefined} onClick={() => onNavigate("trash")}><Trash2 size={17} />Trash</button>
        <button className={`nav ${activeSection === "mcp" ? "active" : ""}`} type="button" aria-current={activeSection === "mcp" ? "page" : undefined} onClick={() => onNavigate("mcp")}><ShieldCheck size={17} />Codex MCP</button>
      </nav>
      <div className="storage">
        <div className="storage-title"><HardDrive size={15} />Storage</div>
        <strong>—</strong>
        <span>Usage will appear after the workspace service is connected.</span>
        <div className="meter" aria-label="Storage usage unavailable"><i style={{ width: "0%" }} /></div>
        <small>Owner • workspace admins</small>
      </div>
    </>
  );
}

interface DriveLayoutProps extends NavigationProps {
  isMenuOpen: boolean;
  onOpenMenu: () => void;
  onCloseMenu: () => void;
  closeButtonRef: RefObject<HTMLButtonElement | null>;
  drawerRef: RefObject<HTMLElement | null>;
}

function DriveLayout({ isMenuOpen, onOpenMenu, onCloseMenu, closeButtonRef, drawerRef, ...navigation }: DriveLayoutProps) {
  return (
    <>
      <aside className="sidebar"><Navigation {...navigation} /></aside>
      {isMenuOpen && (
        <div className="mobile-menu-layer" role="presentation">
          <button className="menu-backdrop" type="button" aria-label="Close navigation menu" onClick={onCloseMenu} />
          <aside ref={drawerRef} className="mobile-drawer" role="dialog" aria-modal="true" aria-label="Drive navigation">
            <div className="drawer-header">
              <span>Navigation</span>
              <button className="icon-button" type="button" aria-label="Close navigation" onClick={onCloseMenu}><X size={20} /></button>
            </div>
            <Navigation {...navigation} />
          </aside>
        </div>
      )}
      <button ref={closeButtonRef} className="mobile-menu-button icon-button" type="button" aria-label="Open navigation" aria-expanded={isMenuOpen} onClick={onOpenMenu}>
        <Menu size={21} />
      </button>
    </>
  );
}

export function App() {
  const [activeSection, setActiveSection] = useState<Section>("drive");
  const [isMenuOpen, setIsMenuOpen] = useState(false);
  const [isAccountOpen, setIsAccountOpen] = useState(false);
  const [isDark, setIsDark] = useState(true);
  const [locale, setLocale] = useState<"en" | "zh-TW">("en");
  const [viewMode, setViewMode] = useState<ViewMode>("list");
  const [uploadTasks, setUploadTasks] = useState<UploadTask[]>([]);
  const menuTriggerRef = useRef<HTMLButtonElement>(null);
  const drawerRef = useRef<HTMLElement>(null);
  const copy = sectionCopy[activeSection];

  useEffect(() => {
    document.documentElement.dataset.theme = isDark ? "dark" : "light";
  }, [isDark]);

  useEffect(() => {
    if (!isMenuOpen) return;
    drawerRef.current?.querySelector<HTMLElement>("button")?.focus();
    const closeOnEscape = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        setIsMenuOpen(false);
        menuTriggerRef.current?.focus();
      }
      if (event.key === "Tab" && drawerRef.current) {
        const focusable = Array.from(drawerRef.current.querySelectorAll<HTMLElement>("button:not([disabled]), [href], input:not([disabled])"));
        const first = focusable[0];
        const last = focusable.at(-1);
        if (!first || !last) return;
        if (event.shiftKey && document.activeElement === first) { event.preventDefault(); last.focus(); }
        if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first.focus(); }
      }
    };
    window.addEventListener("keydown", closeOnEscape);
    return () => window.removeEventListener("keydown", closeOnEscape);
  }, [isMenuOpen]);

  const navigate = (section: Section) => {
    setActiveSection(section);
    setIsMenuOpen(false);
    menuTriggerRef.current?.focus();
  };

  const closeMenu = () => {
    setIsMenuOpen(false);
    menuTriggerRef.current?.focus();
  };

  return (
    <div className="app">
      <DriveLayout activeSection={activeSection} onNavigate={navigate} onNewFolder={() => {}} isMenuOpen={isMenuOpen} onOpenMenu={() => setIsMenuOpen(true)} onCloseMenu={closeMenu} closeButtonRef={menuTriggerRef} drawerRef={drawerRef} />
      <main inert={isMenuOpen}>
        <header className="topbar">
          <label className="search"><Search size={17} aria-hidden="true" /><span className="sr-only">Search file names</span><input aria-label="Search file names" placeholder="Search file names" /></label>
          <div className="account-actions">
            <button className="icon-button" type="button" aria-label="Change language" onClick={() => setLocale(locale === "en" ? "zh-TW" : "en")}><Languages size={18} /><span className="locale">{locale === "en" ? "EN" : "繁中"}</span></button>
            <button className="icon-button" type="button" aria-label="Toggle theme" onClick={() => setIsDark(!isDark)}>{isDark ? <Sun size={18} /> : <Moon size={18} />}</button>
            <div className="account-menu"><button className="account-trigger" type="button" aria-expanded={isAccountOpen} aria-controls="account-options" onClick={() => setIsAccountOpen(!isAccountOpen)}><span className="avatar" aria-hidden="true">I</span><span className="account-copy"><b>IDM REG</b><small>idreg2020@gmail.com</small></span><ChevronDown size={16} /></button>{isAccountOpen && <div id="account-options" className="account-options" role="menu"><button type="button" role="menuitem">Account settings</button><button type="button" role="menuitem">Sign out</button></div>}</div>
          </div>
        </header>
        <section className="content" aria-labelledby="page-title">
          <div className="eyebrow"><ShieldCheck size={14} />CHATGPT PROTECTED</div>
          <h1 id="page-title">{copy.title}</h1>
          <p className="breadcrumb">{copy.title}</p>
          <div className="toolbar"><div className="view-toggle" role="group" aria-label="View mode"><button type="button" aria-label="List view" aria-pressed={viewMode === "list"} onClick={() => setViewMode("list")}><List size={16} /></button><button type="button" aria-label="Grid view" aria-pressed={viewMode === "grid"} onClick={() => setViewMode("grid")}><LayoutGrid size={16} /></button></div><div className="actions"><button type="button" disabled><FolderPlus size={16} />New folder</button><button type="button" disabled><UploadCloud size={16} />Upload folder</button><button className="primary" type="button" disabled><UploadCloud size={16} />Upload files</button></div></div>
          <div className="quota"><HardDrive size={18} /><div><b>Workspace usage is loading</b><span>The API will report used, reserved and quota bytes.</span></div></div>
          {activeSection === "drive" ? <FileList items={[]} viewMode={viewMode} /> : <section className="empty-state" aria-live="polite"><HardDrive size={27} aria-hidden="true" /><h2>{copy.title}</h2><p>{copy.description}</p><p className="service-note">Connect the API service to load live workspace data.</p></section>}
        </section>
        <UploadQueue tasks={uploadTasks} onPause={(id) => setUploadTasks((tasks) => tasks.map((task) => task.id === id ? { ...task, status: "paused" } : task))} onResume={(id) => setUploadTasks((tasks) => tasks.map((task) => task.id === id ? { ...task, status: "uploading" } : task))} onRetry={(id) => setUploadTasks((tasks) => tasks.map((task) => task.id === id ? { ...task, status: "queued", error: undefined } : task))} onCancel={(id) => setUploadTasks((tasks) => tasks.filter((task) => task.id !== id))} onClearCompleted={() => setUploadTasks((tasks) => tasks.filter((task) => task.status !== "completed"))} />
      </main>
    </div>
  );
}
