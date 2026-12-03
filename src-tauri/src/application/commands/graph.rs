use crate::application::graph_layout::build_mock_memory_graph;
use crate::domain::graph::MemoryGraphDto;

#[tauri::command]
pub fn mock_memory_graph(count: Option<u32>) -> MemoryGraphDto {
    build_mock_memory_graph(count.unwrap_or(5000))
}
