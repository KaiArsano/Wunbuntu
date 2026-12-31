# Fenestra QEMU/UEFI acceptance report

Image: `tested.img` (sha256 `a6dd6b9da866f345bd7015ddbf4266b6a5cdc15e6bca980cb66826942c47ebf4`)  
Environment: OVMF (UEFI) 4M, QEMU TCG (no KVM), 2 vCPU, 2048 MB  
Boot to login: 58s  
Result: **57 passed, 0 failed** of 57 checks

| Check | Requirement | Result | Observed |
|---|---|---|---|
| `boot.uefi_to_login` | WUN-QA-002 | PASS | `OVMF -> shim -> signed GRUB -> initramfs -> systemd -> serial login in 58s (software emulation)` |
| `identity.os_release` | WUN-KERNEL-001 | PASS | `7.0.0-56-generic` |
| `identity.user` | WUN-RUNTIME-006 | PASS | `fenestra:1000:/home/fenestra` |
| `services.core_active` | WUN-SVC-001 | PASS | `active` |
| `services.no_failed_units` | WUN-SVC-009 | PASS | `failed units: 0` |
| `kernel.modules_loadable_esp_mounted` | WUN-KERNEL-001 | PASS | `mounted` |
| `security.broker_unprivileged` | WUN-SEC-006 | PASS | `fenestra` |
| `security.helper_mode` | WUN-SVC-004 | PASS | `Groups:	27 1000 1001` |
| `network.dhcp_lease` | WUN-NET-001 | PASS | `1` |
| `fcl.system_status` | WUN-AI-003 | PASS | `}` |
| `fcl.system_info` | WUN-AI-003 | PASS | `}` |
| `fcl.process_list` | WUN-AI-003 | PASS | `      "name": "kworker/0:1-e…` |
| `fcl.device_list` | WUN-AI-003 | PASS | `}` |
| `fcl.storage_list` | WUN-AI-003 | PASS | `}` |
| `fcl.power_status` | WUN-AI-003 | PASS | `}` |
| `fcl.network_status` | WUN-AI-003 | PASS | `}` |
| `fcl.network_list` | WUN-AI-003 | PASS | `}` |
| `fcl.settings_list` | WUN-AI-003 | PASS | `}` |
| `fcl.app_list` | WUN-AI-003 | PASS | `}` |
| `fcl.user_whoami` | WUN-AI-003 | PASS | `}` |
| `fcl.diagnostics_run` | WUN-AI-003 | PASS | `}` |
| `fcl.recovery_list` | WUN-AI-003 | PASS | `}` |
| `fcl.update_check` | WUN-AI-003 | PASS | `}` |
| `fcl.browser_is_opt_in` | WUN-AI-010 | PASS | `      recovery: Approve the exact action (fcl run --yes, or the approval dialog) and run again; check Settings > AI > Pe` |
| `fcl.browser_unsupported_truthful` | WUN-AI-004 | PASS | `      recovery: This function is not available on this system. See docs/Compatibility/feature-coverage-matrix.md for the` |
| `fcl.backlight_unsupported_truthful` | WUN-AI-004 | PASS | `      recovery: This function is not available on this system. See docs/Compatibility/feature-coverage-matrix.md for the` |
| `file.create` | WUN-COMP-018 | PASS | `}` |
| `file.create_on_disk` | WUN-COMP-018 | PASS | `created by the Fenestra test suite` |
| `file.read` | WUN-COMP-018 | PASS | `"content": "created by the Fenestra test suite",` |
| `file.mkdir_list` | WUN-COMP-018 | PASS | `1` |
| `file.copy` | WUN-COMP-018 | PASS | `SAME` |
| `file.move` | WUN-COMP-018 | PASS | `moved.txt` |
| `file.search` | WUN-COMP-019 | PASS | `1` |
| `file.info` | WUN-COMP-018 | PASS | `"kind": "file",` |
| `approval.r3_refused_without_yes` | WUN-AI-014 | PASS | `1 command(s) need fresh approval. Re-run with --yes to approve exactly the commands shown above.` |
| `approval.nothing_deleted` | WUN-AI-014 | PASS | `moved.txt` |
| `approval.r3_runs_with_yes` | WUN-AI-015 | PASS | `0` |
| `security.path_traversal_denied` | WUN-SEC-011 | PASS | `      error: denied: path escapes the user's home directory` |
| `security.no_shell_interpolation` | WUN-AI-005 | PASS | `$(id)` |
| `security.parser_rejects` | WUN-AI-018 | PASS | `1:18: argument-type: argument 2 (content) must be a quoted string` |
| `grants.revocation_denies` | WUN-AI-012 | PASS | `      recovery: Approve the exact action (fcl run --yes, or the approval dialog) and run again; check Settings > AI > Pe` |
| `grants.regrant_allows` | WUN-AI-012 | PASS | `z` |
| `control.stop_blocks_resume_restores` | WUN-AI-022 | PASS | `1` |
| `os_auth.destructive_op_needs_explicit_grant` | WUN-AI-020 | PASS | `      recovery: Approve the exact action (fcl run --yes, or the approval dialog) and run again; check Settings > AI > Pe` |
| `os_auth.privileged_op_fails_truthfully_on_missing_device` | WUN-AI-004 | PASS | `      error: denied: device must be a /dev/sdX, /dev/vdX, /dev/nvmeXnY or /dev/mmcblkX path` |
| `planner.nl_to_fcl` | WUN-UI-017 | PASS | `}` |
| `planner.refuses_shell` | WUN-AI-005 | PASS | `1` |
| `settings.set_persists` | WUN-ADM-007 | PASS | `1` |
| `settings.schema_rejects_bad_value` | WUN-ADM-013 | PASS | `      error: denied: appearance.theme must be one of light, dark, auto` |
| `memory.remember_list` | WUN-AI-024 | PASS | `1` |
| `memory.refuses_credentials` | WUN-SEC-010 | PASS | `Sensitive { reason: "content looks like a password and is never stored in memory" }` |
| `memory.forget` | WUN-AI-024 | PASS | `0` |
| `shell.human_sudo_works` | WUN-COMP-028 | PASS | `uid=0(root) gid=0(root) groups=0(root)` |
| `audit.structured_without_arguments` | WUN-AI-023 | PASS | `7 file.write audit records, 0 contain the content` |
| `desktop.serving` | WUN-UI-001 | PASS | `1` |
| `boot.reboot_persists_data` | WUN-COMP-004 | PASS | `created by the Fenestra test suite  "appearance.theme": "dark"` |
| `boot.shutdown` | WUN-QA-002 | PASS | `qemu exit code 0` |

Full transcripts: `qemu-test-report.json` (command and observed output per check).

Scope note: this is emulator evidence. It is not physical-hardware evidence (WUN-QA-013) and covers the core image profile; see the release readiness report for deferred items.
