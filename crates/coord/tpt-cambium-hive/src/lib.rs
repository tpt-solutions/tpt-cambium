// SPDX-License-Identifier: MIT OR Apache-2.0
//! Coordination: LABOR / TASKS (Phase 6). Depends only on `tpt-cambium-core`.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tpt_cambium_core::error::Result;
use tpt_cambium_core::identity::NodeId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskStatus {
    Backlog,
    Assigned,
    InProgress,
    Done,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub assignee: Option<NodeId>,
    pub status: TaskStatus,
}

#[derive(Clone, Debug, Default)]
pub struct Hive {
    tasks: HashMap<String, Task>,
}

impl Hive {
    pub fn new() -> Self {
        Hive::default()
    }

    pub fn add(&mut self, task: Task) -> Result<()> {
        self.tasks.insert(task.id.clone(), task);
        Ok(())
    }

    pub fn assign(&mut self, id: &str, who: NodeId) -> Result<()> {
        if let Some(t) = self.tasks.get_mut(id) {
            t.assignee = Some(who);
            t.status = TaskStatus::Assigned;
        }
        Ok(())
    }

    pub fn set_status(&mut self, id: &str, status: TaskStatus) -> Result<()> {
        if let Some(t) = self.tasks.get_mut(id) {
            t.status = status;
        }
        Ok(())
    }

    pub fn by_status(&self, status: TaskStatus) -> Vec<&Task> {
        self.tasks.values().filter(|t| t.status == status).collect()
    }

    pub fn count(&self) -> usize {
        self.tasks.len()
    }
}
