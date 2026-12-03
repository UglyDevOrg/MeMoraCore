import { useCallback, useEffect, useRef, useState, type PointerEvent as ReactPointerEvent } from "react";
import {
  readSideNavCollapsed,
  readSideNavWidth,
  SIDE_NAV_MAX,
  SIDE_NAV_MIN,
  writeSideNavCollapsed,
  writeSideNavWidth,
} from "./sideNavStorage";

export function useSideNav() {
  const [width, setWidth] = useState(readSideNavWidth);
  const [collapsed, setCollapsed] = useState(readSideNavCollapsed);
  const [resizing, setResizing] = useState(false);
  const dragging = useRef(false);

  useEffect(() => {
    writeSideNavWidth(width);
  }, [width]);

  useEffect(() => {
    writeSideNavCollapsed(collapsed);
  }, [collapsed]);

  const toggleCollapsed = useCallback(() => {
    setCollapsed((value) => !value);
  }, []);

  const startResize = useCallback(
    (event: ReactPointerEvent<HTMLDivElement>) => {
      if (collapsed) return;
      event.preventDefault();
      dragging.current = true;
      setResizing(true);
      event.currentTarget.classList.add("is-dragging");
      const handle = event.currentTarget;
      const startX = event.clientX;
      const startWidth = width;

      const onMove = (moveEvent: PointerEvent) => {
        if (!dragging.current) return;
        const next = startWidth + (moveEvent.clientX - startX);
        setWidth(Math.min(SIDE_NAV_MAX, Math.max(SIDE_NAV_MIN, next)));
      };

      const onUp = () => {
        dragging.current = false;
        setResizing(false);
        handle.classList.remove("is-dragging");
        window.removeEventListener("pointermove", onMove);
        window.removeEventListener("pointerup", onUp);
      };

      window.addEventListener("pointermove", onMove);
      window.addEventListener("pointerup", onUp);
    },
    [collapsed, width],
  );

  return {
    width,
    collapsed,
    resizing,
    showLabels: !collapsed && width >= 88,
    toggleCollapsed,
    startResize,
  };
}
