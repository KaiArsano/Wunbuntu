# Wunbuntu Technical References

| Field | Value |
|---|---|
| Document ID | WUN-REF-001 |
| Version | 0.1.1 |
| Status | Proposed reference index |
| Updated | 2026-12-30 |

This index lists project-supplied documentation and the official references checked while preparing the initial architecture baseline. Individual pages and package versions must be rechecked when a release is selected.

## Windows 11 references supplied by the project

- Windows documentation hub: https://learn.microsoft.com/windows
- User features: https://support.microsoft.com/windows
- Client management: https://learn.microsoft.com/windows/client-management/
- Design guidance: https://learn.microsoft.com/windows/apps/design
- Application APIs: https://learn.microsoft.com/windows/apps/api-reference
- Kernel and driver architecture: https://learn.microsoft.com/windows-hardware/drivers/kernel
- Security: https://learn.microsoft.com/windows/security
- Networking: https://learn.microsoft.com/windows/security/book/operating-system-security-network-security
- Command-line documentation: https://learn.microsoft.com/windows-server/administration/windows-commands/windows-commands
- Driver development: https://learn.microsoft.com/windows-hardware/drivers/
- Sysinternals: https://learn.microsoft.com/sysinternals/

These documents are product and platform references, not permission to copy proprietary source, icons, trademarks, artwork or protected text.

## Ubuntu and GNOME references supplied by the project

- Ubuntu documentation: https://docs.ubuntu.com/
- Ubuntu Desktop help: https://help.ubuntu.com/
- Ubuntu release notes: https://documentation.ubuntu.com/release-notes/
- GNOME Human Interface Guidelines: https://developer.gnome.org/hig
- GTK and related libraries: https://developer.gnome.org/documentation/introduction/overview/libraries.html
- Ubuntu OS documentation: https://ubuntu.com/os/docs
- Snap documentation: https://snapcraft.io/docs
- Ubuntu security documentation: https://documentation.ubuntu.com/security/
- Netplan documentation: https://netplan.readthedocs.io/
- Ubuntu manpages: https://manpages.ubuntu.com/
- Ubuntu Server documentation: https://ubuntu.com/server/docs
- Ubuntu kernel documentation: https://ubuntu.com/kernel/docs

## Initial platform and desktop references

- Ubuntu 26.04 LTS release notes: https://documentation.ubuntu.com/release-notes/26.04/
- Ubuntu 26.04 LTS announcement: https://lists.ubuntu.com/archives/ubuntu-announce/2026-April/000323.html
- Kubuntu 26.04 LTS release notes: https://www.kubuntu.org/news/kubuntu-26-04-release-notes/
- Kubuntu downloads and support information: https://www.kubuntu.com/download/
- KDE application design and Qt/Kirigami guidance: https://develop.kde.org/hig/kde_app_design/
- KDE software overview: https://kde.org/download/

## Kernel, application sandbox and formal verification references

- Linux kernel programming languages: https://docs.kernel.org/process/programming-language.html
- Flatpak sandbox permissions and portals: https://docs.flatpak.org/en/latest/sandbox-permissions.html
- Ubuntu AppArmor documentation: https://ubuntu.com/os/docs/latest/how-to/security/apparmor/
- Dafny language and verification overview: https://dafny.org/dafny/
- Dafny reference manual: https://dafny.org/dafny/DafnyRef/DafnyRef

## Spec framework

The specification structure is adapted to Wunbuntu from the project's own software specification framework:
https://github.com/uzairjaved-prog/Spec/tree/main/docs/software-specification

The project template is adapted from:
https://github.com/uzairjaved-prog/Spec/blob/main/templates/specification-template.md

## Reference maintenance

- Prefer official documentation and release notes over third-party summaries.
- Record the exact release/version used to make implementation decisions.
- Revalidate package versions, support windows and security guidance before each release.
- A documentation URL is not proof that Wunbuntu has implemented or verified a feature.


## Platform capability and implementation references

### Windows 11 comparison material

These sources help identify user-facing workflows and broad platform domains. They are comparison references, not specifications to copy or a promise to reproduce Windows internals.

- Windows 11 overview for administrators: https://learn.microsoft.com/en-us/windows/whats-new/windows-11-overview
- Windows operating-system security: https://learn.microsoft.com/en-us/windows/security/operating-system-security/
- Windows security architecture and device management: https://learn.microsoft.com/en-us/windows/security/book/operating-system-device-management
- Windows design and application guidance: https://learn.microsoft.com/en-us/windows/apps/design/

### KDE and Linux desktop integration

These are primary implementation references for the selected KDE Plasma / Wayland desktop, subject to release-version compatibility.

- KDE developer documentation: https://develop.kde.org/docs/
- Plasma themes, effects and plugins: https://develop.kde.org/docs/plasma/
- KWin scripting and window management: https://develop.kde.org/docs/plasma/kwin/
- KDE application design guidance: https://develop.kde.org/hig/kde_app_design/
- PipeWire multimedia framework: https://docs.pipewire.org/
- NetworkManager API and administrator documentation: https://networkmanager.dev/docs/api/latest/
- systemd documentation and manual pages: https://www.freedesktop.org/software/systemd/man/latest/
- Flatpak sandbox permissions and portals: https://docs.flatpak.org/en/latest/sandbox-permissions.html
- xdg-desktop-portal interfaces: https://flatpak.github.io/xdg-desktop-portal/
- CUPS printing documentation: https://openprinting.github.io/cups/
- SANE scanner project: https://www.sane-project.org/

### Installation, storage and device trust

- Ubuntu 26.04 Desktop installation tutorial: https://ubuntu.com/desktop/docs/en/26.04/tutorial/install-ubuntu-desktop/
- Ubuntu 26.04 hardware-backed disk encryption explanation: https://ubuntu.com/desktop/docs/en/26.04/explanation/hardware-backed-disk-encryption/
- Linux kernel documentation: https://www.kernel.org/doc/
- Linux kernel documentation index: https://docs.kernel.org/
- Ubuntu security documentation: https://documentation.ubuntu.com/security/
- Ubuntu AppArmor documentation: https://ubuntu.com/os/docs/latest/how-to/security/apparmor/

## Reference applicability and maintenance

- Windows documentation is used to identify comparison domains and user workflows. It does not authorize copying Windows code, proprietary assets, branding, undocumented interfaces or protected text.
- KDE/Plasma, Ubuntu, Linux, Flatpak, systemd, NetworkManager and other upstream documentation is used to select and integrate supported components. Wunbuntu must record the exact version actually used in each release manifest.
- Some references describe optional or conditional technologies. Their presence here does not mean the feature is part of the first release.
- The selected Kubuntu/Ubuntu LTS release and exact package snapshot govern compatibility. Revalidate links, versions, security guidance, licence terms and support dates at each release.
- A reference link is not implementation evidence. Every shipped capability requires traceable tests, inspection or other acceptance evidence as defined in the capability matrix and QA specification.


## Change history

| Version | Date | Author | Summary | Approval |
|---|---|---|---|---|
| 0.1.1 | 2026-12-30 | Project maintainer | Expanded official Windows comparison, KDE, installation, security and platform references | Proposed |
