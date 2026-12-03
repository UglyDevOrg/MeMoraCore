import { NavLink, Outlet } from "react-router-dom";
import { IconPlus, IconSearch, IconSettings, IconTimeline } from "../ui/icons";
import { TitleBar } from "./TitleBar";
import { useSideNav } from "./useSideNav";

export function AppShell() {
  const { width, collapsed, resizing, showLabels, toggleCollapsed, startResize } = useSideNav();

  return (
    <div className={`app-frame${resizing ? " is-resizing" : ""}`}>
      <TitleBar navCollapsed={collapsed} onToggleNav={toggleCollapsed} />
      <div className={`app-shell${collapsed ? " is-collapsed" : ""}`}>
        <aside
          className={`side-nav${collapsed ? " is-collapsed" : ""}`}
          style={{ width: collapsed ? 0 : width }}
          aria-label="Основная навигация"
          aria-hidden={collapsed}
        >
          <div className="side-nav-inner">
            <NavLink to="/" end className="nav-btn" title="Спросить" tabIndex={collapsed ? -1 : undefined}>
              <IconSearch />
              {showLabels && <span>Спросить</span>}
            </NavLink>
            <NavLink to="/timeline" className="nav-btn" title="Timeline" tabIndex={collapsed ? -1 : undefined}>
              <IconTimeline />
              {showLabels && <span>Timeline</span>}
            </NavLink>
            <button type="button" className="nav-btn" title="Добавить" disabled tabIndex={collapsed ? -1 : undefined}>
              <IconPlus />
              {showLabels && <span>Добавить</span>}
            </button>
            <div className="nav-spacer" aria-hidden="true" />
            <NavLink
              to="/settings/api"
              className="nav-btn"
              title="Настройки"
              tabIndex={collapsed ? -1 : undefined}
            >
              <IconSettings />
              {showLabels && <span>Настройки</span>}
            </NavLink>
          </div>
          <div
            className="side-nav-resizer"
            onPointerDown={startResize}
            role="separator"
            aria-orientation="vertical"
            aria-label="Изменить ширину панели"
            aria-hidden={collapsed}
          />
        </aside>

        <div className="app-main">
          <Outlet />
        </div>
      </div>
    </div>
  );
}
