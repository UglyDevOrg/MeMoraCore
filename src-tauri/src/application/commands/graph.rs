use crate::application::graph_layout::{build_memory_graph, build_mock_memory_graph};
use crate::domain::graph::{GraphQuery, MemoryGraphDto};

#[tauri::command]
pub fn mock_memory_graph(count: Option<u32>) -> MemoryGraphDto {
    build_mock_memory_graph(count.unwrap_or(240))
}

#[tauri::command]
pub fn memory_graph(query: Option<GraphQuery>) -> MemoryGraphDto {
    let query = query.unwrap_or(GraphQuery {
        mode: "overview".into(),
        kinds: None,
        limit: None,
        focus_kind: None,
        focus_id: None,
        depth: None,
        pool: None,
    });
    build_memory_graph(&query)
}
