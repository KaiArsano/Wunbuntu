# Wunbuntu Technical References

| Field | Value |
|---|---|
| Document ID | WUN-REF-001 |
| Version | 0.1.0 |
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
