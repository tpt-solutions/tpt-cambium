// SPDX-License-Identifier: MIT OR Apache-2.0
use serde::{Deserialize, Serialize};

/// A single archived knowledge document. Content is addressed by its SHA-256
/// hash; `id` is a human-stable slug used for the seed index.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Document {
    pub id: String,
    pub title: String,
    pub body: String,
    pub tags: Vec<String>,
}

/// The minimal seed knowledge base shipped with Phase 1.
///
/// In Phase 5 this is expanded into the full survival corpus via an
/// import/curation pipeline; the layout (content-addressed, tag-indexed) is
/// unchanged.
pub fn seed() -> Vec<Document> {
    vec![
        Document {
            id: "water-potability".to_string(),
            title: "Making water safe to drink".to_string(),
            body: "Filter turbid water through cloth or sand, then boil for at least one minute. \
If boiling is impossible, solar disinfection (clear bottle, full sun, 6 hours) or a \
properly dosed halogen tablet will reduce pathogens. Store in covered containers."
                .to_string(),
            tags: vec!["water".into(), "health".into(), "sanitation".into()],
        },
        Document {
            id: "food-storage".to_string(),
            title: "Keeping stored food from spoiling".to_string(),
            body: "Keep staples (grain, dried legumes) dry and off the floor in sealed \
containers to defeat rodents and mold. Rotate stock oldest-first. A root cellar or \
shaded earth shelter steadies temperature without power."
                .to_string(),
            tags: vec!["food".into(), "storage".into()],
        },
        Document {
            id: "solar-duty-cycle".to_string(),
            title: "Scheduling compute around solar yield".to_string(),
            body: "Battery state of charge follows the sun. Run heavy, non-urgent work \
(bulk inference, sync, large prints) in the middle of the day when the array is \
positive; defer to a low-power idle at night. Shed non-essential loads when state \
of charge drops below the reserve threshold."
                .to_string(),
            tags: vec!["energy".into(), "scheduling".into()],
        },
        Document {
            id: "mesh-partition".to_string(),
            title: "Surviving network partition and reconnect".to_string(),
            body: "When the mesh splits, each side keeps its own copy of shared state and \
logs changes. On reconnect, exchange change logs and merge by last-writer-wins per \
field or by CRDT rules so no writes are lost. Never block local operation on \
connectivity."
                .to_string(),
            tags: vec!["mesh".into(), "sync".into(), "resilience".into()],
        },
    ]
}
