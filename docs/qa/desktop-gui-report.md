# Fenestra web desktop — browser acceptance report

Image: `fenestra-core-0.1.0-amd64.img`  
Driven with agent-browser (headless Chromium) against the desktop served from inside the VM.

Result: **23 passed, 0 failed** of 23 checks

| Check | Requirement | Result | Observed |
|---|---|---|---|
| `gui.server_reachable` | WUN-UI-001 | PASS | `GET /api/health through QEMU hostfwd` |
| `gui.test_listener_bound` | WUN-SVC-001 | PASS | `1` |
| `gui.desktop_renders` | WUN-UI-001 | PASS | `  - main "FilesTer` |
| `gui.no_simulated_boot_or_lock` | WUN-UI-015 | PASS | `no fake boot/lock text` |
| `gui.no_invented_apps` | WUN-UI-015 | PASS | `"Fenestra desktop\nFiles\nTerminal\nFenestra AI\nNotepad\nTask Manager\nSettings\nfenestra\n12:12 AM\n1/1/2027"` |
| `gui.real_user_in_tray` | WUN-RUNTIME-006 | PASS | `tray: '"fenestra"'` |
| `gui.no_page_errors` | WUN-UI-001 | PASS | `no page errors` |
| `gui.files_lists_home` | WUN-COMP-018 | PASS | `\n📄\n.bash_history\n6.1 KB\n📁\n.cache\ndirectory\n📁\n.config\ndirectory\n📁\n.local\ndirectory\n📄\n.sudo_as_admin_success` |
| `gui.taskmgr_real_processes` | WUN-COMP-029 | PASS | `\t228\tI\t0 B\tEnd task\nkworker/u8:6-events_unbound\t229\tI\t0 B\tEnd task\nkworker/u8:7-scsi_tmf_4\t230\tI\t0 B\tEnd t` |
| `gui.notepad_writes_real_file` | WUN-COMP-018 | PASS | `disk: 'written from the web desktop' · page: l\nFenestra AI\nNotepad\nTask Manager\nSettings\nNotepad\nOpen\nSave\nNew\n` |
| `gui.fcl_console_runs_readonly` | WUN-UI-017 | PASS | `.0.0-56-generic\",\n \"load\": {\n  \"fifteen\": 0.31,\n  \"five\": 0.91,\n  \"one\": 3.34\n },\n \"memory\": {\n  \"ava` |
| `gui.human_shell_opens` | WUN-COMP-028 | PASS | `ings\nNotepad\nOpen\nSave\nNew\nText size\ncreated ~/Documents/gui-test.txt (28 bytes)\nTerminal\nHuman Shell\nFCL Conso` |
| `gui.ai_plans_fcl` | WUN-UI-017 | PASS | `nNew\nText size\ncreated ~/Documents/gui-test.txt (28 bytes)\nFenestra AI\nGoal\nPlan\nPermissions\nMemory\nAudit\nGoal\` |
| `gui.ai_plan_executes_approved` | WUN-AI-014 | PASS | `disk: 'hello'` |
| `gui.ai_permissions_real_grants` | WUN-SEC-006 | PASS | `ead\nObserve + reversible actions\nRevoke\nfile:delete\nObserve + reversible actions\nRevoke\nupdate:read\nObserve + rev` |
| `gui.search_catalogue` | WUN-UI-017 | PASS | `\nHibernate the system\nR3\npower reboot\nReboot the system\nR3\npower shutdown\nShut down the system\nR0\npower brightn` |
| `gui.quick_settings_real_state` | WUN-COMP-021 | PASS | `"Fenestra desktop\nFiles\nTerminal\nFenestra AI\nNotepad\nTask Manager\nSettings\nNotepad\nOpen\nSave\nNew\nText size\nc` |
| `gui.quick_settings_stop_resume` | WUN-AI-022 | PASS | `stopped=true lines after stop: '1' · after resume: '0'` |
| `gui.settings_about_real` | WUN-ADM-007 | PASS | `name\n{\"machine\":\"x86_64\",\"nodename\":\"fenestra\",\"release\":\"7.0.0-56-generic\",\"sysname\":\"Linux\",\"version` |
| `gui.settings_updates_real` | WUN-ADM-004 | PASS | `ServicesAboutAccessibility\nUpdates\nUp to date\nPackage lists last refreshed 11/2/2026, 9:39:50 PM\nCheck again\nInstal` |
| `gui.start_menu` | WUN-COMP-011 | PASS | `"Fenestra desktop\nFiles\nTerminal\nFenestra AI\nNotepad\nTask Manager\nSettings\nNotepad\nOpen\nSave\nNew\nText size\nc` |
| `gui.power_restart_requested` | WUN-COMP-050 | PASS | `ted ~/Documents/gui-test.txt (28 bytes)\nPower\nreboot requested\nfenestra\n12:13 AM\n1/1/2027\n1\nRestart requested\nWa` |
| `gui.vm_rebooted_from_gui` | WUN-QA-002 | PASS | `booted at: 2026-12-31 16:14:01 · desktop reachable again (66s)` |

Screenshots: `build/out/gui/*.png`. Emulator evidence only (WUN-QA-013).
