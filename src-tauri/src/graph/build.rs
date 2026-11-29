use crate::errors::AppError;
use crate::graph::{GraphData, GraphEdge, GraphNode};
use rusqlite::{params, Connection};
use std::collections::HashMap;

pub fn build_file_graph(conn: &Connection, repository_id: &str) -> Result<GraphData, AppError> {
    let mut file_stmt = conn.prepare(
        "SELECT id, relative_path, language FROM files WHERE repository_id = ?1",
    )?;
    let files = file_stmt
        .query_map(params![repository_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut fan_in: HashMap<String, u32> = HashMap::new();
    let mut fan_out: HashMap<String, u32> = HashMap::new();
    let mut edges = Vec::new();

    let mut dep_stmt = conn.prepare(
        "SELECT d.id, d.source_file_id, d.target_file_id, d.dependency_kind
         FROM dependencies d
         INNER JOIN files f ON f.id = d.source_file_id
         WHERE f.repository_id = ?1 AND d.target_file_id IS NOT NULL",
    )?;
    let deps = dep_stmt
        .query_map(params![repository_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    for (id, source, target, kind) in deps {
        *fan_out.entry(source.clone()).or_insert(0) += 1;
        *fan_in.entry(target.clone()).or_insert(0) += 1;
        edges.push(GraphEdge {
            id,
            source,
            target,
            kind,
        });
    }

    let nodes = files
        .into_iter()
        .map(|(id, path, language)| GraphNode {
            label: path.rsplit('/').next().unwrap_or(&path).to_string(),
            fan_in: *fan_in.get(&id).unwrap_or(&0),
            fan_out: *fan_out.get(&id).unwrap_or(&0),
            id: id.clone(),
            path,
            language,
        })
        .collect();

    Ok(GraphData { nodes, edges })
}
