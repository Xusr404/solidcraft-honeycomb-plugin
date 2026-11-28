# Honeycomb Generator upgrade prompts

These prompts guide an AI coding agent through upgrading the existing plugin for SolidCraft 0.45.0. Verify the installed host's capabilities before implementation.

Start each stage with [Shared instructions](00-shared-instructions.md), then provide the corresponding step file. In the same ongoing chat, the shared instructions only need to be supplied once.

1. [Audit and establish a baseline](01-audit-and-baseline.md)
2. [Preview and improve the existing dialog](02-preview-and-dialog.md)
3. [Add bounded honeycomb perforation](03-bounded-perforation.md)
4. [Add placement on a selected planar face](04-planar-face-placement.md)
5. [Save instances and add explicit editing](05-persistent-instances-and-editing.md)
6. [Validate and package the release](06-release-validation.md)

Complete steps 1–3 first for the first useful milestone. Face placement and persistent editing are larger changes that benefit from that verified foundation. Run the applicable release checks for any intermediate release too.

Each step is an implementation request. The agent should complete and verify that stage, report its results, and wait for the next step. These files do not authorize publishing a release.
