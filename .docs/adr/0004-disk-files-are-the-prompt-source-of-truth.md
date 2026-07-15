# Disk Files Are the Prompt Source of Truth

CC Switch Lite removes database-backed prompt profiles and edits each supported harness's single global Markdown file directly. The on-disk file is the only source of truth: external changes refresh an open editor immediately and win over unsaved Lite input, while manual Lite edits require an explicit save and an unsaved-exit warning.

This trades multi-prompt switching for interoperability with editors, dotfile managers, and the harness itself. Reads, watches, and writes follow symbolic-link targets without replacing the link; inaccessible links fail closed. Legacy prompt rows remain untouched but unused and are not imported into a Lite instance.
