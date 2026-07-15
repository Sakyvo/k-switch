# Base on 3.15.0 With Selective Backports

CC Switch Lite uses upstream 3.15.0 as its code baseline because its Codex credential writes are proven in the target workflow and its smaller behavior surface matches Lite's stability goal. Capabilities and security fixes required by Lite are selectively backported from 3.16.5 instead of adopting that release's broad Codex, sync, tool-management, usage, and session feature expansion.

Lite starts its own semantic version line at `1.0.0`. The upstream base version remains attribution metadata, and Lite's database schema numbering evolves independently from upstream schema versions. Automatic updates stay disabled until Lite has its own release endpoint and signing key.
