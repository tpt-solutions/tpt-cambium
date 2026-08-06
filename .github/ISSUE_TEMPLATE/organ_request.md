<!--
SPDX-License-Identifier: MIT OR Apache-2.0
-->
name: New organ / domain request
about: Propose a new domain organ (sensor/control domain) beyond the catalog
title: "[organ] "
labels: organ, enhancement
assignees: ''
---

TPT Cambium models physical self-sufficiency as "organs" — independent domain
crates that depend only on `tpt-cambium-core`. Use this template to propose a
new one.

## Organ name & crate

Proposed crate: `tpt-cambium-____`

## What it sustains

One paragraph: what capability this organ gives a node (e.g. ventilation,
communications, sanitation).

## Sensor / control pattern

Describe the data model → ingestion → control → UI pattern it will follow
(see Phase 3 "sensor-integration pattern" in `todo.md`).

## Hardware assumptions

Edge node type, transport (WiFi/LoRa/Thread), actuators.

## Layering

- [ ] Will depend only on `tpt-cambium-core`, never on sibling domains.
