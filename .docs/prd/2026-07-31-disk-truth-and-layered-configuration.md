# Disk Truth for Skills and MCP, and Layered Provider Configuration

## Problem Statement

Lite tells users one thing while their Harness applications do another.

The Skills page reads only Lite's database, so a user who has skills installed on disk can open Lite and see an empty list. MCP has the same defect in the other direction: a server configured by an external tool, or hand-written into a Harness configuration file, never appears in Lite at all. Because Lite treats its database as configuration truth while the applications actually read disk, the two drift apart continuously and the user has no way to reconcile them. Manual import exists, but it is a one-time snapshot that begins going stale the moment it completes.

Skills carry a second, hidden copy of the same problem. Lite maintains a private master directory and links each application's skills directory into it. That master belongs to no application, is not visible where users look for their skills, and is not covered by any scan. A user who edits the copy their application actually reads can silently diverge from the master, and uninstalling the application that owns the master leaves dangling links.

Provider configuration is unreadable. Everything a provider needs is concatenated into one long text blob, so when a user switches between providers they cannot tell which lines belong to this provider, which are shared across all of them, and which are the final result. The blob is long enough that visual comparison is impractical, which is exactly when users make mistakes about what they are editing.

Saving is also unnecessarily hostile. A legitimate third-party MCP environment block is rejected outright because field names contain the word `TOKEN`, even when the values are plain numeric budgets. The user cannot override the judgement, so a valid configuration simply cannot be saved.

Finally, a set of smaller frictions has accumulated: left-clicking the tray icon opens the shortcut menu even though right-click already does that; the Codex global default model control renders a native, unstyled dropdown; the provider editor shows the credential file above the configuration file; the preferred terminal cannot point at a portable or non-standard executable; configuration directory rows cannot be opened in the system file manager; and the model test configuration carries its own inline save button that contradicts the page-level save.

## Solution

Make disk the source of truth everywhere the Harness reads disk, and split provider configuration into layers a user can actually read.

Skills and MCP become discovered items read from each application's real configuration locations, in the same way global prompt files already work. Lite reads them when the page opens, watches them while the page is visible, and refreshes immediately when an external tool changes them. The database keeps only auxiliary metadata such as installation source and notes. A discovered item is identified by its application plus its disk identifier; identical content aggregates into one row that names every application and path it occupies, while same-name items with different content stay visible as separate variants that are never silently merged or overwritten.

Lite's private Skill master copy is retired. The shared Skill location takes its place as an ordinary, publicly visible disk location that participates in discovery exactly like an application directory. On first run Lite retargets any application Skill link still pointing at a CC Switch master into the shared Skill location, leaving the original content and any plain directories untouched.

Copying an item to another application becomes explicit distribution: a one-shot copy or link with no ongoing synchronization, per-target confirmation on conflict, backups, and whole-batch rollback. Deletion follows disk truth in the same way — deleting a variant removes every disk instance it represents, regardless of who created it.

Provider editing splits into three stacked sections: provider routing configuration, common configuration, and a read-only merged view of the effective configuration. Routing holds only what is needed to reach and authenticate against the provider. Everything else is common configuration. The undeletable `default` profile stops being a database copy and becomes a live view of the Harness's own disk configuration, so it can never be stale. User-created profiles become reusable templates that reach disk only when explicitly applied. Every provider form projects the latest disk or template content and recomputes its merged preview on every change, while only the current provider's save or an actual switch writes the Harness. The merged view distinguishes its three sources by background colour so a long configuration can be read at a glance.

Validation becomes path-aware. Invalid syntax and writes that invade provider routing paths remain blocking errors. Everything else that merely looks secret — including MCP-owned environment blocks — becomes an overridable warning that names the path and never echoes the value.

Alongside this, the tray left-click default flips to opening the main window, and the accumulated interface frictions are cleared.

## User Stories

1. As a user with skills already installed on disk, I want the Skills page to list them, so that Lite reflects reality instead of an empty database.
2. As a user who configured an MCP server with an external tool, I want it to appear in Lite, so that I do not have to re-enter it.
3. As a user who hand-writes a Harness configuration file, I want Lite to treat my edit as truth, so that Lite never silently reverts my work.
4. As a user, I want Lite to read Skills and MCP from each application's real configuration locations, so that what I see is what my application will load.
5. As a user, I want Lite's database to hold only auxiliary metadata for discovered items, so that it can never contradict the disk.
6. As a user, I want Skills discovered for Claude, Codex, Gemini, OpenCode, Hermes, and the shared Skill location, so that every application I actually use is covered.
7. As a user, I want MCP discovered for Claude, Codex, Gemini, OpenCode, and Hermes, so that my main applications stay consistent.
8. As a Claude Desktop user, I want its MCP servers discovered as a secondary compatibility target, so that I can see them without Lite pretending to manage that application.
9. As an OpenClaw user, I want Lite to leave Skills and MCP alone there, so that Lite never invents a configuration format that the application does not define.
10. As a user with a custom configuration directory, I want discovery to scan it, so that overriding a directory does not make my items disappear.
11. As a user, I want scanning to treat a missing directory as empty rather than creating it, so that Lite does not litter my disk with folders I never asked for.
12. As a user, I want the Skills and MCP pages to read disk when I open them, so that the list is never served from a stale copy.
13. As a user, I want external changes to appear immediately while the page is open, so that I can edit in another tool and watch Lite follow.
14. As a user, I want Lite to stop watching when I leave the page, so that a background process is not scanning every application directory while I work.
15. As a user, I want distribution and deletion to re-read disk before writing, so that an action based on a stale view is refused rather than applied.
16. As a user with the same-named item in two applications, I want it aggregated into one row only when the content matches, so that a shared item reads as one thing.
17. As a user, I want an aggregated row to name every application it occupies, so that I know its actual reach.
18. As a user whose same-named skills differ between applications, I want them shown as separate variants, so that Lite never merges two different things behind one name.
19. As a user, I want identical skills in differently named directories still aggregated, with the directory difference marked, so that a cosmetic path difference does not fragment the list.
20. As a user, I want every actual path listed on an aggregated row, so that I can find the files myself.
21. As a user, I want copying an item to another application to be an explicit action, so that nothing spreads across my applications without my say-so.
22. As a user, I want distribution to create no ongoing synchronization, so that each application's copy is afterwards free to evolve on its own.
23. As a user, I want distribution to skip a target that already has identical content, so that Lite does not perform pointless writes.
24. As a user, I want a same-name conflict presented per target with the source, destination, and a difference summary, so that I can decide each case on evidence.
25. As a user, I want to choose keep-destination or overwrite-with-source, so that Lite never merges fields for me.
26. As a user, I want to set a target directory name before distributing a skill, so that I can avoid a collision without renaming the source.
27. As a user, I want a chosen target directory name validated for path safety and conflicts, so that a typo cannot write outside the intended location.
28. As a user, I want a backup taken before any overwrite, so that a bad decision is recoverable.
29. As a user, I want a failed target in a batch distribution to roll the whole batch back, so that I am never left with a half-written set of applications.
30. As a user distributing a skill that exists as a symbolic link, I want only the link replaced, so that the external directory it points at is never rewritten.
31. As a user distributing an MCP server, I want only that server entry changed, so that my other servers and unrelated settings survive untouched.
32. As a user deleting an aggregated variant, I want every disk instance it represents removed, so that deletion actually means gone.
33. As a user, I want deletion to apply equally to items an external tool or I created by hand, so that Lite does not keep a privileged class of items it refuses to remove.
34. As a user, I want a same-name variant with different content left untouched when I delete its sibling, so that deleting one thing never takes another with it.
35. As a user deleting an MCP server, I want only that entry removed from each configuration file, so that the rest of the file is preserved.
36. As a user deleting a skill that is a symbolic link, I want only the link removed, so that the external target it points at survives.
37. As a user, I want the associated auxiliary metadata cleared on deletion, so that no orphaned notes or source records linger.
38. As a user, I want deletion backed up and executed atomically across applications, so that a mid-way failure restores everything.
39. As a Claude Desktop user, I want its instance deleted too when I explicitly delete an aggregated MCP variant that includes it, so that "delete everywhere" is honest.
40. As a Claude Desktop user, I want it excluded from ordinary distribution and editing, so that a compatibility target does not become something Lite pretends to manage.
41. As a user, I want Lite to stop keeping a private Skill master copy, so that there is exactly one place my skills live.
42. As a user, I want the shared Skill location treated as an ordinary discovered location, so that I can inspect and edit it with any tool.
43. As a user, I want the Skill storage location setting removed, so that I am not asked to choose between two masters that should not both exist.
44. As a user upgrading with skills linked into a CC Switch master, I want Lite to retarget those links into the shared Skill location on first run, so that my skills stop depending on another product's private directory.
45. As a user, I want links that already resolve to the shared Skill location left alone, so that a correct setup is not rewritten.
46. As a user with plain skill directories inside an application, I want them left untouched, so that self-contained content is never converted into links behind my back.
47. As a user, I want the original master content preserved rather than deleted during retargeting, so that official CC Switch keeps working.
48. As a user whose shared Skill location already holds a different skill of the same name, I want it kept as a separate variant and the application link left as is, so that retargeting never overwrites content.
49. As a user, I want retargeting to run atomically and roll back completely on failure, so that a partial run cannot break my applications.
50. As a Windows user without symbolic link privileges, I want a failed retarget to leave the item exactly as it was, so that I do not silently end up with two diverging copies.
51. As a Windows user in that situation, I want the item marked as still depending on an external master with a retry entry point, so that I know what happened and how to finish it.
52. As a user, I want Lite never to downgrade a link into a copy on its own, so that only my explicit choice creates independent instances.
53. As a user who deliberately chose copy-based distribution, I want that respected, so that an informed choice is not overridden by the anti-downgrade rule.
54. As a provider editor user, I want the form split into routing, common, and merged sections, so that I can tell at a glance what belongs where.
55. As a Codex user, I want routing configuration limited to the endpoint, credentials, protocol, and the provider definition Codex needs to run, so that the provider-owned part stays short but still works.
56. As a Codex user, I want the credential kept in the credential file rather than duplicated into the main configuration, so that the key lives in exactly one place.
57. As a Claude or Gemini user, I want the same routing boundary applied to my application's own endpoint and authentication fields, so that the model is consistent across applications.
58. As a user, I want models, MCP, hooks, projects, interface settings, and approval policy treated as common configuration, so that they are not trapped inside a provider.
59. As a Codex user, I want menu mappings to stay owned by the provider, so that a per-provider display mapping is not shared unintentionally.
60. As a user, I want an unrecognized new field treated as common configuration rather than discarded, so that Lite does not lose settings it has not been taught about.
61. As a user, I want the `default` profile to be undeletable, so that there is always a live view of my Harness configuration.
62. As a user, I want `default` read live from disk when I open it, so that it can never show me a stale copy.
63. As a user, I want routing fields and the local-route transient overlay stripped out of the `default` view, so that the common layer stays clean.
64. As a user, I want saving `default` to rewrite only the common portion atomically, so that my active provider's routing and proxy overlay survive.
65. As a user, I want every provider referencing `default` to use its latest content automatically, so that Lite does not copy the same configuration into many places.
66. As a user editing `default` when an external tool changes the file, I want the disk version to replace my draft with a clear notice, so that the same rule as global prompt files applies.
67. As a user, I want user-created profiles stored by Lite and excluded from scanning, so that a template I wrote stays exactly as I wrote it.
68. As a user, I want a copy-to-new-profile action, so that I can branch from the current `default` without detaching anything.
69. As a user, I want a copied profile frozen at the moment of copying, so that it does not follow later disk changes.
70. As a user applying a user-created profile, I want the live `default` to become that content afterwards, so that there is only ever one current state on disk.
71. As a user, I want saving a template not to touch the Harness, so that authoring a template is safe.
72. As a user, I want saving or switching a provider that selects a template to count as applying it, so that the rule for reaching disk is predictable.
73. As a user, I want to see the read-only merged result before anything is applied, so that I can check the outcome first.
74. As a user, I want a failed apply to roll back routing, the common portion, the proxy restore backup, and the provider selection together, so that partial writes cannot happen.
75. As a user who edits a template used by several providers, I want other providers left alone until they are next explicitly applied, so that one edit cannot silently rewrite my whole setup.
76. As a user opening a provider that is not currently active, I want its common section to show the latest disk content immediately, so that the form is never a stale projection.
77. As a user, I want the merged preview recomputed on every change without pressing a button, so that what I see always matches what would be written.
78. As a user, I want the merged result computed from the latest disk content by the backend, so that the preview cannot be built from a cached front-end mirror.
79. As a user, I want saving a non-active provider to store only its routing and profile selection, so that editing one provider cannot rewrite the Harness for another.
80. As a user, I want an actual switch to re-read disk and write transactionally, so that the switch always composes from current truth.
81. As a user, I want the merged view to be read-only, so that I am never editing an ambiguous mixture.
82. As a user, I want the merged view to distinguish routing, common, and local-route overlay content by background colour, so that a long configuration is readable without labels cluttering it.
83. As a user, I want the two layers kept mutually exclusive along the routing boundary, so that there is no override puzzle to reason about.
84. As a user, I want any residual conflict resolved in favour of provider routing, so that the rule is unambiguous when it does occur.
85. As a user, I want a `null` value treated as an ordinary configuration value rather than a delete instruction, so that my configuration means what it says.
86. As a user who selects no common configuration, I want the result to contain only routing, so that opting out actually opts out.
87. As a user who turns off a profile, I want nothing from it materialized into my provider, so that the layers stay clean.
88. As a proxy user, I want the local-route overlay applied after composition and never stored as a fourth layer, so that takeover stays temporary.
89. As a proxy user, I want the merged view to mark the overlaid fields distinctly, so that I can see exactly what takeover changes.
90. As a proxy user, I want Lite's proxy address, placeholder token, and ownership marker never absorbed into `default` or routing, so that scanning does not poison my saved configuration.
91. As a proxy user, I want non-routing fields changed by external tools during takeover still discovered into `default`, so that takeover does not freeze my configuration.
92. As a proxy user who lost ownership, I want Lite to clean only its own state and sensitive backups, so that it never overwrites a configuration it no longer owns.
93. As a proxy user, I want a save or switch during takeover to update the restore backup while keeping the overlay on disk, with full rollback on failure, so that takeover survives ordinary work.
94. As a user, I want invalid TOML or JSON rejected, so that Lite never writes a file my application cannot parse.
95. As a user, I want common configuration that writes a provider routing path rejected, so that the layer boundary is enforced rather than merely documented.
96. As a user with an MCP environment block, I want secret-looking names there to produce a warning rather than a rejection, so that a legitimate configuration can be saved.
97. As a user, I want token-budget style numeric fields to stop being treated as credentials, so that a valid third-party MCP saves without a fight.
98. As a user, I want a warning to name only the field path and never echo the value, so that a screenshot of the warning cannot leak a secret.
99. As a user, I want a save-anyway option on warnings, so that I remain the decision-maker for my own configuration.
100. As a user, I want `default` discovery to succeed despite such warnings and merely flag the risk, so that a warning cannot make my live configuration unreadable.
101. As a user, I want automatic extraction to follow the same grading, so that legitimate MCP environment variables are no longer silently dropped.
102. As an upgrading user, I want each legacy provider split into routing plus its former common portion, so that nothing is lost in the move to layers.
103. As an upgrading user, I want the live Harness's non-routing content to become the new `default`, so that migration does not overwrite what my application is currently using.
104. As an upgrading user, I want a legacy common portion equal to `default` to simply select `default`, so that migration does not create redundant profiles.
105. As an upgrading user, I want a differing legacy common portion turned into a migration profile, so that a provider's distinct settings survive.
106. As an upgrading user, I want providers with identical legacy common content to share one migration profile, so that I do not end up with many duplicates.
107. As an upgrading user, I want my existing user-created profiles preserved, so that migration does not discard my own work.
108. As an upgrading user, I want migration to change only Lite-owned data, so that it never writes the Harness on my behalf.
109. As an upgrading user, I want the whole migration to roll back on failure and refuse to run half-applied, so that I never boot into an inconsistent state.
110. As an upgrading user, I want migration reports limited to provider identifiers, profile names, and field paths, so that no configuration value is written to a log or an error message.
111. As an upgrading user, I want a non-active provider to write the Harness only when I next switch to it, so that migration remains inert until I act.
112. As a migrating user, I want MCP servers that exist in no application's configuration skipped, so that Lite does not carry invisible records I can neither see nor delete.
113. As a migrating user, I want the skipped count and names reported without values, so that I know what did not come across.
114. As a migrating user, I want skills in an official master that no application references left behind, so that the same disk-instance rule applies to both integration types.
115. As a migrating user, I want the MCP table import reduced to auxiliary metadata, so that the database can never become a competing source of configuration content.
116. As a migrating user, I want official master skill files no longer copied into a Lite-private directory, so that migration does not recreate the master copy Lite just retired.
117. As a tray user, I want left-click to open and focus the main window by default, so that the obvious action happens without configuration.
118. As a tray user, I want right-click to always show the shortcut menu, so that the quick provider switch remains one click away.
119. As a tray user who prefers the menu on left-click, I want to keep that option, so that the fast switching path is still available to me.
120. As a user who already saved a tray preference, I want my explicit choice preserved when the default flips, so that an upgrade does not change behaviour I deliberately chose.
121. As a Linux user, I want the unsupported setting hidden and existing tray behaviour retained, so that the interface does not offer something the platform cannot do.
122. As a Codex user, I want the global default model control to be an editable rounded combo box, so that it matches the rest of the interface.
123. As a Codex user, I want to type any model identifier into it, so that a candidate list never limits me to known models.
124. As a Codex user, I want a selected candidate saved immediately, and a typed value saved on blur or Enter, so that saving is predictable.
125. As a Codex user, I want Escape to restore the last saved value, so that I can abandon a typo safely.
126. As a Codex user, I want the configuration file shown above the credential file in the provider editor, so that the section I edit most is where I look first.
127. As a Windows user, I want to select a custom terminal executable, so that a portable or non-standard installation can be used.
128. As a Windows user, I want to pick the launch protocol for it, so that Lite passes arguments the executable actually understands.
129. As a Windows user, I want a protocol recommended from the file name but still changeable, so that the common case is automatic and the unusual case is possible.
130. As a Windows user, I want the executable validated on save, so that an obviously wrong path is caught early.
131. As a Windows user whose custom terminal path stops working, I want a fallback to the system default with a notice and my setting preserved, so that a moved file does not break launching or erase my configuration.
132. As a user, I want an open-folder button on every configuration directory row, so that I can inspect any of them without hunting through the file system.
133. As a user, I want the button to open the path currently shown in that row, so that its behaviour matches what I see.
134. As a user, I want a missing directory created and then opened, so that the button always does something useful.
135. As a user, I want opening an unsaved draft path not to save that path, so that inspecting a candidate directory does not commit to it.
136. As a user, I want a failed open reported without changing the path, so that an error never mutates my settings.
137. As a user, I want the model test configuration's inline save button removed, so that there is one save action on the page.
138. As a user, I want model test edits to enter the settings page draft immediately, so that I do not lose input by collapsing a section or switching tabs.
139. As a user, I want the page-level save to submit model test configuration together with my other pending settings, so that saving is a single decision.
140. As a user, I want a failed model test save to keep the page open with a clear message, so that I do not lose the draft.
141. As a user leaving the settings page with an unsaved model test draft, I want the existing discard-changes prompt, so that the warning is consistent with the rest of the page.
142. As a user, I want changing an already-immediate setting not to trigger that prompt, so that the warning stays meaningful.
143. As a Chinese, English, or Japanese user, I want every new string localized in all three languages, so that the interface stays internally consistent.
144. As a security-conscious user, I want no API key, token, or account value written to logs, interface text, error details, or new plaintext intermediate files anywhere in this work, so that the project's standing safety rule holds.

## Implementation Decisions

**Discovery service.** A backend discovery module enumerates Skill and MCP locations per application and returns discovered items carrying their application, real path, kind (plain directory, symbolic link, or configuration entry), link target when applicable, and a content hash. Configuration content is never read from the database. Custom directory overrides feed the same enumeration. Missing paths yield empty results and are not created.

**Aggregation is backend-owned.** The backend groups items into variants by content hash and returns each variant together with its member instances, so the interface and any automation agree on identity without re-implementing the rule. Directory-name differences do not split a variant; they are reported as a marked difference. Same-name items with differing hashes are returned as distinct variants.

**Watch lifecycle mirrors the global prompt contract.** A registration command starts watching the locations relevant to the open page and returns a watch identifier; an unregistration command stops it. Change events carry enough information for the page to re-read. This reuses the existing polling-thread watcher approach rather than introducing a new notification dependency, and keeps watching scoped to page visibility.

**Distribution and deletion are transactional commands.** Distribution takes a variant, a set of targets, a mode (copy or link), an optional target directory name, and a per-target conflict resolution. Deletion takes a variant and removes every represented instance. Both take backups first, write atomically, and roll the entire batch back on any failure. Symbolic links are treated as links: replacing or deleting one never touches the external target. MCP writes touch only the addressed server entry.

**Shared Skill location replaces the private master.** The storage-location setting and the Lite-private master directory are retired. A first-run retarget routine copies content out of any CC Switch master still referenced by an application link into the shared Skill location and repoints the link. Plain directories and links already resolving to the shared location are skipped. A name collision with differing content is preserved as a variant and the link is left as is. The routine records a completion marker so it runs once, and records per-item failure state so an item that could not be relinked is surfaced as still depending on an external master with a retry action. Link creation failure never falls back to copying.

**Composition is backend-owned.** A composition command accepts the provider draft (routing fields plus profile selection) and returns the routing portion, the common portion, the merged effective configuration, a provenance map identifying each entry's source layer, and the validation result. The interface renders and colours from the provenance map and never composes locally, which is what keeps the strict-synchronization rule enforceable. Editor input is debounced before the call.

**Layer boundary is enforced, not conventional.** Routing paths are declared per application. The `default` profile is produced by reading live disk and removing routing paths and the local-route transient overlay. Saving `default` rewrites only the non-routing portion. User-created profiles are Lite-owned rows applied to disk only on an explicit apply, a current-provider save, or an actual switch.

**Validation grading.** Validation returns two distinct classes: blocking errors (syntax failures, and common configuration touching a declared routing path) and overridable warnings (secret-looking names in MCP-owned environment blocks or unknown namespaces). Warnings carry the field path only. The same classifier serves manual saves, automatic extraction, and `default` discovery, where warnings never prevent reading.

**Local route stays an overlay.** Endpoint and credential substitution is applied after composition, immediately before the Harness write, and is stripped again on discovery. It has no persisted layer and no profile representation.

**Schema and settings changes.** A new schema version splits legacy provider configuration into routing plus a profile reference, creates deduplicated migration profiles from differing legacy common portions, and demotes the skill and MCP tables to auxiliary metadata. The skill storage location setting is removed. Settings gain a custom terminal executable path and launch protocol. The tray left-click default flips while an explicitly persisted user value is honoured unchanged. Migration runs as one transaction, refuses a half-applied state, and emits identifiers and field paths only.

**Integration items without a disk instance are not migrated.** MCP records enabled in no application, and master skills referenced by no application, are skipped and reported by count and name.

**Interface changes.** The Codex global default model control becomes an editable combo box owned by the project's component system, preserving arbitrary identifiers with select-to-save, blur-or-Enter-to-save, and Escape-to-restore. The provider editor reorders the configuration file above the credential file. Every configuration directory row gains an open-folder action that opens the currently displayed path, creating it if absent, without persisting a draft path. The model test panel loses its inline save and joins the settings page draft, reusing the existing discard-changes dialog on exit. All new strings ship in Chinese, English, and Japanese.

## Testing Decisions

A good test here asserts externally observable behaviour: what ends up on disk, what the composition command returns, what the user sees and can do. It does not assert internal call sequences, private helper shapes, or database row layouts except where a row is itself the contract. Fixtures use placeholder credentials only; no test may embed a real key or token.

**Backend seam — library-level integration tests.** Tests call the exported library functions the Tauri commands call, running against an isolated test home so real user data is never touched, with temporary directories for pure file modules. This seam carries all disk semantics: discovery across every supported application, aggregation and variant separation, directory-difference marking, distribution including conflict handling and whole-batch rollback, deletion across all represented instances, symbolic-link handling, first-run retargeting including the collision and failure paths, layer splitting and composition, live `default` read and partial write, profile save transactions, validation grading, and the schema migration including the skipped-integration-item report.

Prior art to follow: the global prompt tests are the closest model, since they already cover disk-as-truth reading, symbolic-link semantics, and — importantly for the Windows retarget path — gracefully skipping an assertion when symbolic link creation is denied rather than failing the suite. The existing skill synchronization, MCP command, provider service, provider command, and official migration test files establish the fixture and assertion conventions for their respective areas.

**Frontend seam — mock-service-worker fake backend.** New commands get handlers backed by the shared mock state module, and behaviour is asserted by rendering the real panels and pages. This seam carries presentation and interaction only: the three-section provider form, immediate recomputation of the merged preview, background-colour separation of the three sources, read-only enforcement on the merged view, non-active provider saves not writing the Harness, overridable warning flow, aggregated rows showing applications and paths, conflict confirmation dialogs, the still-depends-on-external-master marker and its retry entry point, tray setting state, custom terminal selection and protocol choice, the open-folder action, and the model test draft with its discard-changes prompt. Disk semantics are not re-implemented here.

Prior art to follow: the existing common-config editor, common-config modal behaviour, provider form, settings dialog, window settings, and prompt panel component tests, plus the existing application-level and settings integration tests for multi-step flows.

**Coverage of the safety rules.** Tests must assert that migration reports and validation warnings contain paths and identifiers but no configuration values, and that discovery never absorbs the local-route overlay into `default` or routing.

## Out of Scope

- Skills and MCP support for OpenClaw. No stable format exists upstream or in this project, and inventing one is explicitly excluded.
- Promoting Claude Desktop to a primary management target. It remains a read-only compatibility target, excluded from ordinary distribution and editing; its only write path is inclusion in an explicit aggregated MCP deletion.
- Any background service that keeps a discovery index warm while the relevant page is closed.
- Any write to the official CC Switch instance's own data. Retargeting reads its master content and leaves it in place.
- Reinstating the previously proposed greyed-out mixed editor and its first-edit detach-and-materialize confirmation. That design was replaced by the three-layer split and is cancelled.
- Extending profile-source colouring or detach interactions beyond the read-only merged view.
- Changing the Codex credential and configuration write behaviour itself, which must remain the proven atomic update with rollback coverage.
- Adopting further upstream capabilities not already agreed as selective backports.

## Further Notes

The tray left-click work is a default-value flip only. The configurable behaviour already exists, was delivered under an earlier issue, and is tested; that issue's completed acceptance record is left as history rather than rewritten, so the flip is tracked as new work.

Two decisions in this document deliberately accept a cost rather than hide it. Retargeting will not complete on Windows without symbolic link privileges, and those items stay marked as depending on an external master until the user retries — this is preferred over a silent copy fallback that would recreate the divergence the whole effort removes. Backend composition adds an inter-process round trip on every keystroke in the provider form, mitigated by debouncing — this is preferred over a front-end mirror of disk content, which would reintroduce a cached second source of truth.

The layers are mutually exclusive by construction rather than by merge precedence: routing paths belong exclusively to the provider and are a blocking error inside common configuration. The residual conflict rule exists as a defensive backstop, not as an expected code path.

Related decision records: the separate-application and shared-Harness boundary, the selective-backport baseline policy, the layered common-configuration and effective-configuration record, the disk-as-prompt-truth record, and the Skills and MCP disk discovery record. Domain vocabulary for every term used here is maintained in the project glossary.
