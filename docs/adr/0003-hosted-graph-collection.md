# 0003 Keep installation authority in a foreground audit helper

The reference Codex workspace denies network access and nested network
namespaces. A grant in a conversation cannot confer host permissions.
The maintainer approved a trusted helper outside that sandbox for R05.

Start the audit in a trusted terminal. Before launching a harness, the
foreground CLI shows preflight and accepts a single grant set from the
operator. It binds that decision to the current worktree and commit.
It never reads grants from the assessed tree or a previous checkpoint.
Keep the existing noninteractive setup options as records only.

Use a fresh private installation with the embedded lock and no lifecycle
scripts. Give the analyzer only read-only JavaScript and TypeScript copies,
the installation and system runtime, in a Linux Bubblewrap namespace with
no network. Do not mount the worktree or project configuration. Discard the
installation and snapshot. Retain the graph in the private report directory
for verified reuse. Scope completeness to supported files and static local
edges. Missing isolation, unresolved imports or limits leave coverage open.
The harness receives a checkpoint after collection, never a host command
channel. Other platforms can supply trusted evidence or decline.

The original JS probe passed even when extensionless TypeScript imports
were unresolved. The recipe now includes TypeScript 5.9.3 from npm
(Apache-2.0, integrity pinned in tooling/dependency-cruiser/lock.json)
and verifies a typed extensionless import. The repository stores package
metadata only. npm installs the unmodified package with its license.
