const WIDTH_KEY = "mmc.sideNav.width";
const COLLAPSED_KEY = "mmc.sideNav.collapsed";

export const SIDE_NAV_MIN = 48;
export const SIDE_NAV_MAX = 220;
export const SIDE_NAV_DEFAULT = SIDE_NAV_MIN;

export function readSideNavWidth(): number {
  const raw = localStorage.getItem(WIDTH_KEY);
  const value = raw ? Number(raw) : SIDE_NAV_DEFAULT;
  if (!Number.isFinite(value)) return SIDE_NAV_DEFAULT;
  return Math.min(SIDE_NAV_MAX, Math.max(SIDE_NAV_MIN, value));
}

export function writeSideNavWidth(width: number) {
  localStorage.setItem(WIDTH_KEY, String(width));
}

export function readSideNavCollapsed(): boolean {
  return localStorage.getItem(COLLAPSED_KEY) === "1";
}

export function writeSideNavCollapsed(collapsed: boolean) {
  localStorage.setItem(COLLAPSED_KEY, collapsed ? "1" : "0");
}
