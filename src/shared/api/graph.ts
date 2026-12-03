import { invoke } from "@tauri-apps/api/core";

export type GraphKind = "note" | "chat" | "idea" | "doc" | "link" | "voice";

export type GraphNodeDto = {
  id: number;
  kind: GraphKind;
  title: string;
  x: number;
  y: number;
  r: number;
  degree: number;
};

export type GraphLinkDto = {
  id: string;
  source: number;
  target: number;
};

export type MemoryGraphDto = {
  nodes: GraphNodeDto[];
  links: GraphLinkDto[];
  world: number;
};

export function mockMemoryGraph(count = 5000) {
  return invoke<MemoryGraphDto>("mock_memory_graph", { count });
}
