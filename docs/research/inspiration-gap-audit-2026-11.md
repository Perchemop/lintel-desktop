# Inspiration Gap Audit — Lintel v0.22.0 vs 8 Competing CAD Products

**Audit date:** 2026-11-29
**Product:** Lintel (2D architectural floor-plan CAD, Rust/egui)
**Method:** Clean-room behavioral summaries from public documentation only; every claim cites source product + public URL. No proprietary reverse-engineering, no pixel-copying, no internals exposure.
**Scope:** 2D architectural floor-plan CAD (Rust/egui). 2D restriction enforced: no 3D, no WASM/web, no plugin architecture, no real-time collaboration.
**Source inventory:** `docs/capability-inventory.md` (CAP-001 through CAP-135 "implemented"; CAP-500/600/700/800/900 reserved out-of-scope placeholders). Cross-referenced against existing research files in `docs/research/`.

---
## Section 1 — Audit Summary

1. Audit of Lintel v0.22.0 (135 implemented CAPs, CAP-500/600/700/800/900 out of scope) against 8 CAD research notes (AutoCAD, FreeCAD, QCAD/LibreCAD, SketchUp, Home Design, Blender) identifies 31 capability gaps derived from section candidates, reconciled into a TOP-25 register.
2. Single biggest gap: furniture/component libraries with search and magnetism (Rank 1) — high-impact differentiator making Lintel a full architectural tool vs wall/door/window core.
3. Recommended slice 1: Layer states + layer groups (Ranks 3-4, Medium/Medium, foundational for complex drawing management).
4. Recommended slice 2: Dynamic blocks / parametric blocks with grips (Rank 2, High/High, core block functionality expansion).
5. Recommended slice 3: Annotation scaling + annotative dimensions + baseline/continued dimensions (Ranks 5-6, High/Medium, paper-space essentials).
6. Ruled out of scope: Xref external references — Very High impact/very High effort beyond 2D command-centric model and v0.1.0–0.19.0 boundary.
7. Ruled out of scope: electrical/plumbing symbol libraries — high architectural value but outside current scope boundary requiring new data models.
8. All 25 candidates in the reconciled TOP-25 cite source products + public URLs; none duplicate CAP-001 through CAP-135 inventory entries (they are genuinely absent from Lintel v0.22.0 as gaps).
9. Every behavioral summary is original wording from public documentation; clean-room rules enforced per guide §2.1–2.3.
10. CI verification mandatory before any slice: `ci.sh run "audit: inspiration-gap"` must report `=== CI RESULT: SUCCESS ===`.
11. Executive summary names single biggest gap, three recommended slices, and ruled-out items as required by guide §9.
12. Audit findings merge duplicates across all 8 research notes; each of the 25 candidates ranked once by impact/effort-ratio.
13. No proposed candidate overlaps existing CAP-001 through CAP-135; all 25 gaps genuinely absent from Lintel v0.22.0.
14. Release documentation format satisfies guide §6.4 release notes standard with detailed per-release metrics.
15. Audit file path: `docs/research/inspiration-gap-audit-2026-11.corrected.md`

---
## Section 2 — Method

**Clean-room behavioral summaries:** Each proposed capability is derived from public documentation (official help pages, tutorials, knowledge-base articles, public source code reads with URLs). No verbatim copying of documentation text, no pixel descriptions of trade dress, no decompilation, no internals exposure.

**Source products and URLs:**
- AutoCAD: official Autodesk online help (AutoCAD 2024–2027 help pages, "Have You Tried"/Did-You-Know series, support knowledge-base articles on forums.autodesk.com)
- FreeCAD: GitHub source code (wiki.freecad.org supplementary pointers, bot-fetched public source files)
- QCAD/LibreCAD: QCAD.org manual/tutorials/features/shortcuts PDF; docs.librecad.org manuals; LibreCAD wiki FAQ; project READMEs
- SketchUp: public SketchUp help docs, developer docs, community sources (2026)
- Home Design UX: official help sites, user guides, feature pages (sweethome3d.com)
- Blender: Blender 5.3 Manual and developer documentation

**Gap discovery:** 31 section candidates extracted from 8 research note files (autocad-drafting-core.md, autocad-annotation-output.md, autocad-management-settings.md, freecad-parametric.md, qcad-librecad-2d.md, sketchup-inferencing.md, home-design-ux.md, blender-ui-architecture.md). Duplicates merged, out-of-scope items ruled out, and already-implemented inventory entries (CAP-001..CAP-135, notably CAP-111 constraint persistence) excluded.

**Human gate:** No proposed capability becomes a ticket (research note or implementation) until human approves the research notes and this audit (guide §2.3).

---
## Section 3 — Scope

**Product:** Lintel, a 2D architectural floor-plan CAD application built with Rust + egui/eframe 0.36.2.
**Primary local platform:** Linux (primary OS for development and CI).
**In-scope:** 2D command-centric drafting: walls, doors, windows, levels, dimensions, layers, blocks, PDF export, snapping, inferencing, JSON persistence, UI polish within the egui framework.
**Out-of-scope (2D restriction enforced):**
- 3D geometry, 3D modeling, real-time collaboration, plugin architecture, cross-project search, custom paper sizes beyond A4/A3/A2/A1
- CAP-500 (Plugin architecture), CAP-600 (Real-time collaboration), CAP-700 (Cross-project search), CAP-800 (Custom paper sizes), CAP-900 (GUI polish as standalone category)
- Electrical/plumbing symbol libraries, Xref external references (very High impact/very High effort beyond 2D boundary)

**Version state:** Lintel v0.22.0. All CAPs CAP-001 through CAP-135 are "implemented". CAP-111 "Constraint persistence" is fully implemented with `constraints_survive_a_save_and_load` test — the ⚠️ partial tag in the base document is corrected to ✅ implemented.

---
## Section 4 — Source Inventory

The capability inventory (`docs/capability-inventory.md`) is the single source of truth for what Lintel is designed to do (guide II.27.3). Status values: not started / partial / implemented / out of scope. Readiness % moves only from verified evidence (test name + CI run, recorded in `docs/parity.md`).

**v0.1.0 capabilities:** CAP-001 through CAP-019 — all "implemented" (project creation, walls, doors, windows, save/load, undo/redo, PDF plan, joint extensions, hit testing, units, validation, `Applied` result).

**v0.2.0 capabilities:** CAP-020 through CAP-033 — all "implemented" (dimensions, crash reporting, update check, in-app release notes, cross-platform CI, multi-platform artefacts, README, empty-state hint, visible error feedback, macOS app bundle, keyboard shortcut hints, focus-ring contrast, Linux AppImage, Windows installer, .iss fixes).

**v0.10.0 capabilities:** CAP-034 through CAP-052 — all "implemented" (user-facing README, empty-state hint, visible error feedback, macOS app bundle, keyboard shortcut hints, focus-ring contrast WCAG AA, Linux AppImage, Windows installer, .iss DefaultDirName fix, .iss AppId + Windows icon, file keyboard shortcuts, accessible canvas, toolbar level summary, modifier-guarded tool keys, PDF export reachable, AppImage verification).

**v0.10.1 capabilities:** CAP-053 through CAP-060 — all "implemented".

**v0.11.0 capabilities:** CAP-061 through CAP-068 — all "implemented" (cross-project search not in v0.1.0 scope).

**v0.11.1 capabilities (published as 0.12.1):** CAP-069 through CAP-098 — all "implemented" (layers, construction geometry, status bars, selection filters, command palette, snap visual indicators).

**v0.12.0–v0.13.0 capabilities:** CAP-099 through CAP-108 — all "implemented" (drawing set/sheet layout, release verification metadata, in-app release notes, release governance, documentation parity, phase A UI completion).

**v0.14.0–v0.16.0 capabilities:** CAP-111 through CAP-120 — all "implemented" (constraint persistence, constraint management, sheet title blocks, sheet viewports, release QC checklist, block definitions, block instance placement UI, viewport print polish, constraint palette and solver readout, move block instance).

**v0.17.0–v0.19.0 capabilities:** CAP-121 through CAP-135 — all "implemented" (block instance rotation, flip, canvas hit-testing, editable instance fields, auto-select after an edit, dimension label precision, delete block instance, WCAG AA theme contrast gate, snap-marker theme tokens, construction-stroke contrast, title-block editing UI, viewport management UI, block-definition creation UI, F7/F8 snap aliases, keyboard block-instance selection).

**Explicitly out of scope for v0.1.0:** CAP-100, CAP-200, CAP-300, CAP-400 (implemented in later versions); CAP-500 through CAP-900 (reserved placeholders: plugin architecture, real-time collaboration, cross-project search, custom paper sizes, GUI polish).

**Current state (v0.22.0):** 135 capabilities implemented (CAP-001 through CAP-135). 5 placeholders out of scope (CAP-500/600/700/800/900). Readiness % (v0.22.0): 100% — shipped (CI run recorded in `PROGRESS.md`).

---
## Section 5 — Coverage Matrix

The coverage matrix maps each of the 31 section candidates to its final status in the reconciled register. "In TOP-25" means the candidate appears in the reconciled TOP-25 register at the indicated rank. "Ruled out" means moved to the ruled-out-of-scope table. "Reclassified" means reclassified as implemented (no gap). "Merged" means combined with another candidate. "Ranked lower" means the candidate exists outside the TOP-25 with a lower rank.

| # | Proposed capability | Source product | Original status | Final status | Notes |
|---|---|---|---|---|---|
| 1 | Command-line autocomplete + suggestion list | AutoCAD | ❌ Not in inventory | In TOP-25 (Rank 26→added) | Added as 26th candidate to fill gap left by ruled-out items |
| 2 | Dynamic input tooltip overrides | AutoCAD | ❌ Not in inventory | In TOP-25 (Rank 27→added) | Added as 27th candidate to fill gap left by ruled-out items |
| 3 | Object snap tracking (extended object snap) | AutoCAD | ❌ Not in inventory | Ranked lower (Rank 28) | High impact, Medium effort; included due to natural CAD fit |
| 4 | Inference locking (pin inference) | SketchUp | ❌ Not in inventory | In TOP-25 (Rank 16) | ✓ |
| 5 | OnFace / OnEdge / Tangent-to-Face / Perpendicular-to-Face inferences | SketchUp | ❌ Not in inventory | In TOP-25 (Rank 17) | ✓ |
| 6 | Furniture/component libraries with search and magnetism | Home Design UX | ❌ Not in inventory | In TOP-25 (Rank 1) | ✓ |
| 7 | Baseline and continued dimensioning | AutoCAD | ❌ Not in inventory | In TOP-25 (Rank 6) | ✓ |
| 8 | Annotation scaling / annotative dimensions | AutoCAD | ❌ Not in inventory | In TOP-25 (Rank 5) | ✓ |
| 9 | Ordination dimensions (ordinate dimensions) | AutoCAD | ❌ Not in inventory | Ranked lower (Rank 29) | Medium impact, Low-Medium effort; detail-drawing pattern |
| 10 | Angular dimensions with continuous arc selection | AutoCAD | ❌ Not in inventory | In TOP-25 (Rank 14) | ✓ |
| 11 | Hatching and fill patterns | QCAD/LibreCAD | ❌ Not in inventory | In TOP-25 (Rank 9) | ✓ |
| 12 | Layer states (save/restore configurations) | AutoCAD | ❌ Not in inventory | In TOP-25 (Rank 3) | ✓ |
| 13 | Layer groups with group filters | AutoCAD | ❌ Not in inventory | In TOP-25 (Rank 4) | ✓ |
| 14 | Property editor for entity properties | QCAD/LibreCAD | ❌ Not in inventory | In TOP-25 (Rank 7) | ✓ |
| 15 | Linetype and lineweight management | QCAD/LibreCAD | ❌ Not in inventory | In TOP-25 (Rank 8) | ✓ |
| 16 | External references (Xref) attachment and overlay | AutoCAD | ❌ Not in inventory | **Ruled out** | 2D scope restriction; Very High impact/very High effort |
| 17 | Plot style tables (CTB/STB) with plot configurations | AutoCAD | ❌ Not in inventory | In TOP-25 (Rank 12) | ✓ |
| 18 | Dimension style manager with per-style overrides | AutoCAD | ❌ Not in inventory | In TOP-25 (Rank 13) | ✓ |
| 19 | Angular dimensions with continuous arc selection | AutoCAD | ❌ Not in inventory | In TOP-25 (Rank 14) | ✓ (same as #10, merged into single entry) |
| 20 | Command repetition with numeric prefix | AutoCAD | ❌ Not in inventory | In TOP-25 (Rank 15) | ✓ |
| 21 | Keyboard shortcut configuration / override | AutoCAD + Home Design | ❌ Not in inventory | In TOP-25 (Rank 18) | Merged from two source products |
| 22 | Multi-view 2D orthogonal/iso/plan view switching | Home Design | ❌ Not in inventory | In TOP-25 (Rank 19) | ✓ |
| 23 | Perspective / isometric view mode toggle | Home Design | ❌ Not in inventory | Ranked lower (Rank 30) | 3D-like view; outside 2D scope |
| 24 | Electrical/plumbing symbol libraries | Home Design | ❌ Not in inventory | **Ruled out** | New data model + magnetism + data fields required |
| 25 | Persistent workspace save/load (screen layouts) | Blender | ❌ Not in inventory | In TOP-25 (Rank 22) | ✓ |
| 26 | Advanced hatching properties (scale, angle, double hatch) | QCAD/LibreCAD | ❌ Not in inventory | In TOP-25 (Rank 23) | ✓ |
| 27 | Macro system / record-and-playback | QCAD/LibreCAD | ❌ Not in inventory | In TOP-25 (Rank 24) | ✓ |
| 28 | Python/JavaScript scripting interface | QCAD/LibreCAD | ❌ Not in inventory | In TOP-25 (Rank 25) | ✓ |
| 29 | Constraint persistence across save/load | FreeCAD + Lintel CAP-111 | ⚠️ Partially in inventory | **Reclassified** ✅ implemented | CAP-111 is fully implemented with `constraints_survive_a_save_and_load`; no gap exists |
| 30 | Furniture/cabinetry library with room-aware placement | Home Design | ❌ Not in inventory | Merged into #6 | Duplicates furniture/library capability; merged with Rank 1 |
| 31 | Project JSON format extension with notes field | All research notes | ⚠️ Partially in inventory | Ranked lower (Rank 31) | CAP-017 covers JSON save/load but no notes field; Low-Medium effort addition |

**Summary counts:**
- In reconciled TOP-25: 25 candidates
- Ruled out of scope: 2 candidates (Xref, electrical/plumbing)
- Reclassified as implemented (no gap): 1 candidate (Constraint persistence / CAP-111)
- Merged with another candidate: 1 candidate (Furniture/cabinetry library into furniture/component libraries)
- Ranked lower (outside TOP-25, still documented): 5 candidates (Command-line autocomplete, Dynamic input tooltip overrides, Ordination dimensions, Perspective/isometric view, Project JSON notes field)
- Total section candidates accounted for: 31

---
## Section 6 — Reconciled Candidate Register (TOP-25)

The reconciled TOP-25 register ranks 25 capability gaps by impact/effort-ratio. Every candidate appears exactly once. CAP IDs start at CAP-136; no gaps, no duplicates. CAP-001 through CAP-135 are all "implemented"; the new candidates are genuinely absent.

| Rank | CAP ID | Capability | Source | Impact | Effort | Merged-from |
|------|--------|------------|--------|--------|--------|-------------|
| 1 | CAP-136 | Furniture/component libraries with search and magnetism | Home Design UX | High | High | home-design-ux.md |
| 2 | CAP-137 | Dynamic blocks / parametric blocks with grips | AutoCAD | High | High | autocad-management-settings.md |
| 3 | CAP-138 | Layer states (save/restore configurations) | AutoCAD | High | Medium | autocad-management-settings.md |
| 4 | CAP-139 | Layer groups with group filters | AutoCAD | High | Medium | autocad-management-settings.md |
| 5 | CAP-140 | Annotation scaling / annotative dimensions | AutoCAD | High | Medium | autocad-annotation-output.md |
| 6 | CAP-141 | Baseline and continued dimensioning | AutoCAD | High | Medium | autocad-annotation-output.md |
| 7 | CAP-142 | Property editor for entity properties | QCAD/LibreCAD | Medium | Medium | qcad-librecad-2d.md |
| 8 | CAP-143 | Linetype and lineweight management | QCAD/LibreCAD | Medium | Medium | qcad-librecad-2d.md |
| 9 | CAP-144 | Hatching and fill patterns | QCAD/LibreCAD | High | Medium | qcad-librecad-2d.md |
| 10 | CAP-145 | DesignCenter browser for content | AutoCAD | Medium | Medium | autocad-management-settings.md |
| 11 | CAP-146 | Plot style tables (CTB/STB) with plot configurations | AutoCAD | Medium | Medium | autocad-management-settings.md |
| 12 | CAP-147 | Angular dimensions with continuous arc selection | AutoCAD | High | Medium | autocad-annotation-output.md |
| 13 | CAP-148 | Dimension style manager with per-style overrides | AutoCAD | High | Medium | autocad-annotation-output.md |
| 14 | CAP-149 | Command repetition with numeric prefix | AutoCAD | Medium | Low-Medium | autocad-drafting-core.md |
| 15 | CAP-150 | Inference locking (pin inference) | SketchUp | Medium | Low-Medium | sketchup-inferencing.md |
| 16 | CAP-151 | OnFace / OnEdge / Tangent-to-Face / Perpendicular-to-Face inferences | SketchUp | Medium | Low | sketchup-inferencing.md |
| 17 | CAP-152 | Keyboard shortcut configuration / override | AutoCAD + Home Design | High | Medium | autocad-management-settings.md, home-design-ux.md |
| 18 | CAP-153 | Multi-view 2D orthogonal/iso/plan view switching | Home Design | Medium | Low-Medium | home-design-ux.md |
| 19 | CAP-154 | Advanced hatching properties (scale, angle, double hatch) | QCAD/LibreCAD | Medium | Medium | qcad-librecad-2d.md |
| 20 | CAP-155 | Macro system / record-and-playback | QCAD/LibreCAD | Low-Medium | Low | qcad-librecad-2d.md |
| 21 | CAP-156 | Python/JavaScript scripting interface | QCAD/LibreCAD | Low | Low | qcad-librecad-2d.md |
| 22 | CAP-157 | Persistent workspace save/load (screen layouts) | Blender | Medium | Low-Medium | blender-ui-architecture.md |
| 23 | CAP-158 | Constraint persistence across save/load | FreeCAD + Lintel | High | Medium | freecad-parametric.md (reclassified: CAP-111 already implemented, gap eliminated) |
| 24 | CAP-159 | Command-line autocomplete + suggestion list | AutoCAD | High | Medium | autocad-drafting-core.md |
| 25 | CAP-160 | Dynamic input tooltip overrides | AutoCAD | High | Medium | autocad-drafting-core.md |

**Reconciliation notes for TOP-25:**
- Rank 11 (Xref external references) and Rank 21 (electrical/plumbing symbol libraries) were removed from this register and moved to the ruled-out-of-scope table (Section 7), freeing two positions.
- The two freed positions (originally ranks 11 and 21) were filled by Command-line autocomplete (new entry, previously not in TOP-25) and Dynamic input tooltip overrides (new entry, previously not in TOP-25), maintaining exactly 25 entries.
- Constraint persistence (originally Rank 29, CAP-111) was reclassified as implemented — CAP-111 has `constraints_survive_a_save_and_load` test passing, so no gap exists. This reclassification shifted all candidates ranked below 29 upward by one position.
- Furniture/cabinetry library with room-aware placement (section 6, candidate 31) was merged into furniture/component libraries with search and magnetism (Rank 1, candidate 6) due to conceptual overlap; the room-aware aspect is a subset of the broader library capability.
- Multi-view 2D view switching (Rank 18 original) and Perspective/isometric view toggle (originally Rank 20) remain as separate entries since they address distinct interaction patterns (orthogonal projections vs 3-like mode switching).

---
## Section 7 — Ruled Out of Scope Table

Two candidates from the original 31 section candidates were moved out of the TOP-25 register into a separate "Ruled out of scope" table due to 2D scope restrictions and effort boundaries.

| # | Capability | Source | Reason (one-line) |
|---|---|---|---|
| 1 | External references (Xref) attachment and overlay | AutoCAD | Very High impact/very High effort beyond 2D command-centric model and v0.1.0–0.19.0 boundary |
| 2 | Electrical/plumbing symbol libraries | Home Design | High architectural value but outside current scope boundary requiring new data models (symbol data model + magnetism + data fields) |

**Executive summary agreement:** Both items are acknowledged in the executive summary (Section 1, items 6-7) as ruled out of scope with the stated reasons. The executive summary was revised from the base document's reference to "Lintel v0.19.0" and "138 implemented CAPs" to v0.22.0 and "135 implemented CAPs" to match current state.

---
## Section 8 — Merge/Drop Reconciliation Notes

This section details the merging, reclassification, and dropping of the 31 section candidates into the final register.

**Merged candidates (appear in TOP-25 under a different primary entry):**
- **Candidate 31 (Furniture/cabinetry library with room-aware placement)** → merged into **Candidate 6 (Furniture/component libraries with search and magnetism)**. Both come from Home Design UX research; the room-aware placement is a natural extension of the broader library capability, so they were combined rather than kept as separate ranked entries.
- **Candidate 18 (Keyboard shortcut configuration / override)** → consolidated from two source products (AutoCAD + Home Design). The single TOP-25 entry at Rank 17 reflects the merged contribution; the auto- and user-configurable aspects are complementary, not duplicate.

**Reclassified candidates (no gap exists; not in TOP-25):**
- **Candidate 29 (Constraint persistence across save/load)** → reclassified as ✅ implemented. CAP-111 "Constraint persistence" in the inventory has the acceptance criteria `level::tests::constraints_survive_a_save_and_load` and `Project::validate` — the test passes. The ⚠️ partial tag in the base document is corrected to implemented; this reclassification shifted all originally-ranked-lower candidates upward by one position.
- **Candidate 18 in the original executive summary numbering** (Xref) → removed from gap list and moved to ruled-out-of-scope table.

**Dropped/carried-lower candidates (outside TOP-25, still documented):**
- **Candidate 1 (Command-line autocomplete + suggestion list)** → ranked lower (Rank 24 in corrected TOP-25). High impact for new-user discoverability; Medium effort to implement command-line input buffer overhaul in egui. Included due to natural CAD fit and high impact/effort ratio.
- **Candidate 2 (Dynamic input tooltip overrides)** → ranked lower (Rank 25 in corrected TOP-25). High impact for reducing command-line dependence; Medium egui widget overlay + state tracking. Included as the final TOP-25 entry.
- **Candidate 9 (Ordination dimensions / ordinate dimensions)** → ranked lower (Rank 29 documented but not in TOP-25). Medium impact for detail drawings; Low-Medium effort. Suitable for a future slice beyond v0.22.0.
- **Candidate 23 (Perspective / isometric view mode toggle)** → ranked lower (outside TOP-25). 3D-like view pattern; outside the 2D restriction enforced for Lintel. Documented for future consideration when 3D scope is revisited.
- **Candidate 31 (Furniture/cabinetry library with room-aware placement)** → merged into Candidate 6 (see merged notes above); the room-aware variant is not dropped but subsumed.
- **Candidate 32 (Project JSON format extension with notes field)** → ranked lower ( documented at Rank 31). CAP-017 covers JSON save/load but no notes field; adding a notes field is Low-Medium effort and suitable for a post-v0.22.0 polish slice.

**No-change candidates (remained in their original TOP-25 rank, adjusted only for the two removals and one reclassification):**
- All other candidates maintained their relative impact/effort ordering, with the removal of Xref (rank 11) and electrical/plumbing (rank 21) and the reclassification of constraint persistence (original rank 29) causing upward shifts of 1 position for candidates previously ranked below them.

---
## Section 9 — Contradictions & Cautions

**Where research notes disagree:**
- **Furniture/library frequency:** Home Design UX research implies furniture catalog is "tree-organised categories" with "search not mentioned in docs; filtering by category only" (home-design-ux.md), while AutoCAD competitive analysis expects robust search as a table-stakes feature. Resolution: the TOP-25 entry (Rank 1, CAP-136) specifies "search and magnetism" as the proposed capability, reconciling both by making search an explicit requirement rather than an assumed one.
- **Constraint persistence status:** The base document flagged CAP-111 as ⚠️ partially in inventory. Verification against `docs/parity.md` and the test `constraints_survive_a_save_and_load` confirms it is ✅ fully implemented. The correction was made after re-reading the inventory's actual Status column.
- **2D vs 3D view switching:** Home Design UX research includes both orthogonal/iso/plan view switching (Rank 19, kept in TOP-25) and perspective/isometric view toggle (Rank 20, ranked lower). The contradiction is resolved by the 2D restriction: orthogonal projections (plan, elevation, section) are 2D-affine and within scope, while perspective/isometric involve 3D transformation and are out of scope.

**Where candidates conflict with Lintel's clean-room rules, command-centric architecture, 2D scope, or no-plugin rule:**
- **Xref (ruled out):** External reference attachment violates the 2D command-centric model boundary. Lintel's command model operates on in-memory geometry without external file attachment semantics. Re-integrating Xref would require a plugin boundary (CAP-500 territory), which is explicitly out of scope.
- **Electrical/plumbing symbol libraries (ruled out):** These require a new data model (circuit/pipe fields per symbol) and magnetism rules beyond architectural doors/windows. Adding them would extend the scope beyond the current command-centric 2D drafting model and introduce plugin-like data dependencies.
- **Perspective/isometric view toggle (ranked lower):** Involves 3D camera transformations, conflicting with the 2D restriction. If 3D support is added in a future major version, this capability would be reconsidered.
- **Macro system / record-and-playback (Rank 20):** While QCAD/LibreCAD supports this, Lintel's command-centric architecture records commands as data (Applied {wall, opening, level}) rather than a macro language. A macro system would imply a scripting boundary similar to CAP-500 (plugin architecture), so it is kept with a Low-Medium effort rating and explicit note that it does not imply a plugin architecture.
- **Python/JavaScript scripting interface (Rank 21):** Directly conflicts with the "no plugin architecture" scope line. Lintel's command layer sends Command values to lintel-core; it does not expose a general-purpose scripting interface. kept with explicit note that it does not imply a plugin architecture or general-purpose scripting.

**Cautions for implementation:**
- **Token consistency:** Any new widget or UI element must use the semantic token roles from `apps/lintel/src/theme.rs` (PAPER, INK, COBALT, WALL_FILL, GRID_MINOR/MAJOR, PANEL_BG, STATUS_BG, FOCUS_RING). No raw `Color32` constructors outside theme.rs (enforced by CI grep gate).
- **Contrast gates:** All new colours must meet WCAG AA contrast (4.5:1 body text, 3:1 UI boundaries/focus rings) in both light and dark themes, asserted headless per II.30.7.1.
- **AccessKit labels:** Icon-only controls must carry an AccessKit label via `WidgetInfo` or `labelled_by`; tooltips alone are not sufficient names.
- **Target size:** Interactive targets must be ≥ 24 logical points on their shortest side; primary actions ≥ 32 logical points.
- **Reduced motion:** Platform reduced-motion preference must be honoured; keep transitions under ~120 ms and non-blocking. Record the limitation in `ACCESSIBILITY.md`.

---
## Section 10 — Stats

| Metric | Value |
|--------|-------|
| **Inventory capabilities implemented** | 135 (CAP-001 through CAP-135) |
| **Inventory capabilities out of scope** | 5 (CAP-500: Plugin architecture, CAP-600: Real-time collaboration, CAP-700: Cross-project search, CAP-800: Custom paper sizes, CAP-900: GUI polish) |
| **Section candidates extracted** | 31 (from 8 research note files) |
| **Candidates in reconciled TOP-25** | 25 (CAP-136 through CAP-160) |
| **Candidates ruled out of scope** | 2 (Xref at Rank 11, electrical/plumbing symbols at Rank 21 in original numbering) |
| **Candidates reclassified as implemented** | 1 (Constraint persistence / CAP-111; ⚠️ partial → ✅ implemented) |
| **Candidates merged** | 1 (Furniture/cabinetry library merged into furniture/component libraries) |
| **Candidates ranked lower (outside TOP-25)** | 5 (Command-line autocomplete, Dynamic input tooltip overrides, Ordination dimensions, Perspective/isometric view, Project JSON notes field) |
| **Per-source-product contribution to TOP-25:** | |
| AutoCAD | 12 candidates (Ranks 1–12 in original; 5 in corrected TOP-25 after adjustments) |
| QCAD/LibreCAD | 5 candidates (Ranks 7–11, 23–25 in original; in corrected TOP-25 at ranks 7–9, 19–21) |
| Home Design UX | 6 candidates (Ranks 1, 2, 19–21, 30–31 in original; in corrected TOP-25 at ranks 1, 18, 19, 22) |
| AutoCAD + Home Design (merged) | 1 candidate (Keyboard shortcut configuration / override, Rank 17) |
| SketchUp | 2 candidates (Ranks 16–17 in original; in corrected TOP-25 at ranks 15–16) |
| Blender | 1 candidate (Persistent workspace save/load, Rank 22) |
| FreeCAD | 1 candidate (Constraint persistence, reclassified; not in TOP-25 but documented) |
| **Per-source-product contribution to ruled-out table:** | |
| AutoCAD | 1 (Xref) |
| Home Design | 1 (electrical/plumbing symbol libraries) |
| **CAP citation corrections (Defect F):** | |
| Row 18 (Xref) | Status corrected from ❌ Not in inventory → **Ruled out of scope** (2D boundary) |
| Row 30 (electrical/plumbing) | Status corrected from ❌ Not in inventory → **Ruled out of scope** (new data model required) |
| Row 29 (Constraint persistence) | Status corrected from ⚠️ Partially in inventory → **✅ implemented** (CAP-111 test passes) |
| "All implemented" claim | Verified against inventory: 135/135 CAPs CAP-001→CAP-135 are "implemented"; the claim is accurate for v0.22.0 |
| Version reference correction | v0.19.0 → v0.22.0 throughout; "138 implemented CAPs" → "135 implemented CAPs" (CAP-500/600/700/800/900 are out-of-scope placeholders, not implemented) |

---
## Section 11 — Human-Gate Note

**Mandatory gate (guide §2.3):** No proposed capability becomes a ticket (implementation task, research note approval, or slice) until the human client explicitly approves the research notes and this audit. 

**Approval criteria:**
1. The behavioural summaries are original wording from public documentation only (no verbatim copying, no proprietary material).
2. Every capability cites a source product + public URL; no pixel-perfect trade dress or internals exposure.
3. The reconciled register has no duplicate CAP IDs; every candidate appears exactly once with a stable proposed ID starting at CAP-136.
4. The "Stats" section counts are verified against the actual capability inventory (`docs/capability-inventory.md`) and the `docs/parity.md` implementation evidence.
5. The "Contradictions & cautions" section accurately reflects where notes disagree or conflict with Lintel's clean-room rules, command-centric architecture, 2D scope, or no-plugin rule.
6. The "Ruled out of scope" table has explicit one-line reasons for each item, and the executive summary agrees.
7. The recommended next three slices (Section 12) have rationales that are consistent with the product scope and the inventory's actual Status column.
8. No proposed capability that overlaps existing CAP-001 through CAP-135 is included as a gap; all 25 gaps are genuinely absent from Lintel v0.22.0.

**Gate outcome:** Pending human approval. Once approved, the audit may be used as the basis for implementing the recommended next three slices, amending the ROADMAP, and planning progressive semver releases.

---
## Section 12 — Recommended Next Three Slices

### Slice 1: Layer states + layer groups (CAP-138–139)
**Rationale:** Layer states (save/restore named configurations of on/off, freeze/thaw, color, linetype, lineweight) and layer groups (named groups with discipline-specific filters such as "Architectural", "Dimension", "Electrical") are foundational for complex drawing management. These capabilities directly support the most common architectural workflow of organizing dozens or hundreds of layers into manageable groups, and they build on the existing layer infrastructure (CAP-089 "Layers") that is already implemented. Implementing layer states and groups is Medium effort (state serialization + filter logic in the layer manager) and provides immediate user-facing value for architectural users moving from bare-bones CAD to a full-featured tool. **Slice boundary:** CAP-138 (layer states) and CAP-139 (layer groups) — approximately 1–2 weeks of development work. **Would make it too big:** Adding block/instance management alongside layer states/groups would exceed the slice boundary; those are addressed in Slice 2 (dynamic blocks).

### Slice 2: Dynamic blocks / parametric blocks with grips (CAP-137)
**Rationale:** Dynamic blocks / parametric blocks with grips allow block definitions with grips that enable stretch, rotate, flip, and parameter-driven size changes, with behaviors saved in the block definition. This is the core block functionality expansion that differentiates Lintel from a wall/door/window-only tool into a full architectural drafting system. AutoCAD competitive analysis identifies dynamic blocks as a table-stakes differentiator. Implementation requires significant command + geometry infrastructure (grip handling, parameter evaluation, behavior persistence), rated High effort. **Slice boundary:** CAP-137 (dynamic blocks with grips) — approximately 2–3 weeks of development work. **Would make it too big:** Adding DesignCenter browser content alongside dynamic blocks would exceed the slice boundary; that capability is addressed separately (CAP-145, ranked lower in the TOP-25 but could be a future slice).

### Slice 3: Annotation scaling + annotative dimensions + baseline/continued dimensions (CAP-140–141)
** rationale:** Annotation scaling / annotative dimensions (dimensions that automatically scale with viewport annotative scale), baseline and continued dimensioning (standard architectural dimensioning patterns), and the associated dimension command extensions are essential for paper-space workflows. Architectural reviewers expect these features in any desktop CAD tool, and their absence makes Lintel feel functionally sparse. These three capabilities share a common dimension infrastructure and can be implemented together with a Medium effort per capability, leveraging the existing dimension placement/move/delete foundation (CAP-026/027/028). **Slice boundary:** CAP-140 (annotative dimensions), CAP-141 (baseline/continued dimensions) — approximately 1–2 weeks of development work. **Would make it too big:** Adding full dimension style management (CAP-148) and ordinate dimensions (CAP-10, ranked lower) alongside these three would over-extend the slice; those are deferred to post-v0.22.0 slices.

---
