# Network and Connectivity Specification

| Field | Value |
|---|---|
| Document ID | WUN-NET-001 |
| Version | 0.1.0 |
| Status | Proposed |
| Owner | Platform networking |
| Approver | Project maintainer |
| Scope | Wired/wireless connectivity, DNS, VPN and application networking |
| Updated | 2026-12-30 |

## 1. Purpose

Provide stable connectivity and clear network controls while reusing the Linux and Ubuntu networking stack.

## 2. Scope

The initial product uses the Linux network stack and NetworkManager for desktop network configuration. Existing Ubuntu resolver, DHCP, Wi-Fi, Bluetooth and VPN integration is retained where supported. Wunbuntu adds desktop settings and user-friendly status integration only where needed.

## 3. Definitions

| Term | Definition |
|---|---|
| NetworkManager | Desktop-oriented network connection and device manager |
| DNS | Domain Name System |
| VPN | Virtual private network |
| Network namespace | Linux isolation boundary for network interfaces and routing |

## 4. Requirements and rules

| ID | Requirement or rule | Priority | Verification evidence |
|---|---|---|---|
| WUN-NET-001 | Network configuration MUST use the distribution-supported NetworkManager stack for the initial desktop. | Must | Service/package inspection |
| WUN-NET-002 | Network secrets MUST be stored through supported credential mechanisms and excluded from logs. | Must | Secret-handling tests |
| WUN-NET-003 | Applications and AI tools MUST receive network access only according to their declared sandbox permissions. | Must | Sandbox tests |
| WUN-NET-004 | Network failure MUST not prevent offline login or basic local desktop operation. | Must | Offline test |
| WUN-NET-005 | DNS, proxy and VPN state MUST be visible to users and recoverable through system settings. | Should | UX and integration tests |

## 5. Design, process and implementation

Use upstream Linux networking and NetworkManager. The initial desktop must support common Ethernet and Wi-Fi workflows, saved networks, captive portal handling, proxy settings and supported VPN plugins. Do not create a parallel TCP/IP stack.

Network access for Flatpak apps is controlled by sandbox permissions. AI agent tools should have network access disabled unless a task requires it; external services receive only approved task data. The UI must make it clear when a plugin or model request sends data off-device.

## 6. Dependencies and interfaces

Linux kernel networking, NetworkManager, DHCP and DNS services, Wi-Fi firmware, VPN plugins, desktop portals, firewall policy and application sandboxing.

## 7. Exceptions and open questions

| ID | Question | Impact | Owner | Resolution gate |
|---|---|---|---|---|
| WUN-NET-OQ-001 | Which VPN types are included in the first supported image? | Dependency set | Network | Package policy |
| WUN-NET-OQ-002 | What is the default firewall configuration for desktop installs? | Security and usability | Security | Threat-model review |

## 8. Verification and acceptance

Test Ethernet, supported Wi-Fi adapters, reconnect, sleep/resume, DNS resolution, VPN connection where supported, proxy/captive portal behaviour, firewall state, sandboxed network denial and offline operation. Publish known hardware limitations.

## 9. Related documents

- [Drivers](../Drivers/specification.md)
- [Security](../Security/specification.md)
- [UI](../UI/specification.md)
- [QA](../QA/specification.md)

## 10. Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.0 | 2026-12-30 | Project maintainer | Initial network specification | Proposed |
