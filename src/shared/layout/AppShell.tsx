import { NavLink, Outlet } from "react-router-dom";
import { SettingsModal } from "../../features/settings/SettingsModal";
import { useSettingsModal } from "../../features/settings/SettingsModalContext";
import { useT } from "../i18n/useT";
import { IconPlus, IconSearch, IconSettings, IconTimeline } from "../ui/icons";
import { TitleBar } from "./TitleBar";
import { useSideNav } from "./useSideNav";

export function AppShell() {
  const t = useT();
  const { openSettings } = useSettingsModal();
  const { width, collapsed, resizing, showLabels, toggleCollapsed, startResize } = useSideNav();

  return (
    <div className={`app-frame${resizing ? " is-resizing" : ""}`}>
      <TitleBar navCollapsed={collapsed} onToggleNav={toggleCollapsed} />
      <div className={`app-shell${collapsed ? " is-collapsed" : ""}`}>
        <aside
          className={`side-nav${collapsed ? " is-collapsed" : ""}`}
          style={{ width: collapsed ? 0 : width }}
          aria-label={t("nav.main")}
          aria-hidden={collapsed}
        >
          <div className="side-nav-inner">
            <NavLink to="/" end className="nav-btn" title={t("nav.ask")} tabIndex={collapsed ? -1 : undefined}>
              <IconSearch />
              {showLabels && <span>{t("nav.ask")}</span>}
            </NavLink>
            <NavLink
              to="/timeline"
              className="nav-btn"
              title={t("nav.timeline")}
              tabIndex={collapsed ? -1 : undefined}
            >
              <IconTimeline />
              {showLabels && <span>{t("nav.timeline")}</span>}
            </NavLink>
            <button
              type="button"
              className="nav-btn"
              title={t("nav.add")}
              disabled
              tabIndex={collapsed ? -1 : undefined}
            >
              <IconPlus />
              {showLabels && <span>{t("nav.add")}</span>}
            </button>
            <div className="nav-spacer" aria-hidden="true" />
            <button
              type="button"
              className="nav-btn nav-btn-settings"
              title={t("nav.settings")}
              tabIndex={collapsed ? -1 : undefined}
              onClick={() => openSettings("appearance")}
            >
              <IconSettings />
              {showLabels && <span>{t("nav.settings")}</span>}
            </button>
          </div>
          <div
            className="side-nav-resizer"
            onPointerDown={startResize}
            role="separator"
            aria-orientation="vertical"
            aria-label={t("nav.resize")}
            aria-hidden={collapsed}
          />
        </aside>

        <div className="app-main">
          <Outlet />
        </div>
      </div>
      <SettingsModal />
    </div>
  );
}
