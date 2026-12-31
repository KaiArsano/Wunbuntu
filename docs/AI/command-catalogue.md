# Fenestra Command Catalogue (WUN-AI-002/028)

Generated from `crates/fcl-catalogue` by `fcl catalogue`. Risk tiers: R0 observe · R1 reversible · R2 persistent/external · R3 privileged/destructive. Every command must be registered here before the parser will accept it.

```
app.list                 R0 app:read                   List installed applications
app.search               R0 app:read                   Search the application catalogue
app.open                 R1 app:launch                 Open an installed application by name
app.close                R1 app:launch                 Close an application's windows
app.install              R2 app:install                Install an application from an authorized source
app.uninstall            R3 app:install                Remove an installed application
browser.profiles         R0 browser:read               List browser profiles the user has authorized
browser.select           R1 browser:session            Select the authorized browser profile for subsequent commands
browser.windows          R0 browser:read               List browser windows
browser.window_new       R1 browser:session            Open a new browser window
browser.window_close     R1 browser:session            Close a browser window
browser.tabs             R0 browser:read               List tabs in the selected profile
browser.tab_new          R1 browser:session            Open a new tab, optionally at a URL
browser.tab_select       R1 browser:session            Make a tab current
browser.tab_close        R1 browser:session            Close a tab
browser.navigate         R1 browser:navigate           Navigate the current tab to a URL
browser.back             R1 browser:navigate           Go back in history
browser.forward          R1 browser:navigate           Go forward in history
browser.reload           R1 browser:navigate           Reload the current page
browser.search           R1 browser:navigate           Search the web from the selected profile
browser.read             R0 browser:read               Read the current page's text and controls
browser.find             R0 browser:read               Locate a page control by accessible name or text
browser.click            R2 browser:interact           Activate a located page control
browser.fill             R1 browser:interact           Enter text into a located form field without submitting
browser.review           R0 browser:read               Preview exactly what the current form would submit
browser.submit           R2 browser:submit             Submit the reviewed form
browser.bookmarks        R0 browser:read               List bookmarks
browser.bookmark_add     R2 browser:write              Add a bookmark
browser.bookmark_remove  R2 browser:write              Remove a bookmark
browser.history          R0 browser:read               List recent history entries
browser.history_clear    R2 browser:write              Clear browsing history
browser.downloads        R0 browser:read               List downloads
browser.download         R2 browser:download,file:write Download a URL to a file
browser.upload           R2 browser:upload,file:read   Upload a local file to a located file input
browser.settings_get     R0 browser:read               Read a browser setting
browser.settings_set     R2 browser:write              Change a browser setting
browser.extensions       R0 browser:read               List installed extensions
browser.extension_install R2 browser:write              Install an extension
browser.extension_remove R3 browser:write              Remove an extension
browser.permissions      R0 browser:read               List site permissions
browser.permission_set   R3 browser:security           Change a site permission
system.status            R0 system:read                Read host, uptime, load, memory and kernel status
system.info              R0 system:read                Read operating-system and hardware identity
system.notify            R1 system:notify              Show a desktop notification
diagnostics.run          R0 system:read                Run read-only diagnostics (failed units, disk, memory, network)
system.lock              R1 session:control            Lock the session
system.logout            R2 session:control            End the current session
process.list             R0 process:read               List processes
process.info             R0 process:read               Read details for one process
process.kill             R2 process:control            Terminate a process owned by the user
service.list             R0 service:read               List systemd units and their state
service.status           R0 service:read               Read one unit's state
service.start            R3 service:control            Start a system unit (OS authorization)
service.stop             R3 service:control            Stop a system unit (OS authorization)
service.restart          R3 service:control            Restart a system unit (OS authorization)
user.whoami              R0 user:read                  Read the acting user
user.list                R0 user:read                  List local accounts
user.create              R3 user:admin                 Create a local account (OS authorization)
user.delete              R3 user:admin                 Delete a local account (OS authorization)
window.list              R0 window:read                List desktop windows
window.focus             R1 window:control             Focus a window
window.snap              R1 window:control             Snap a window to an edge
window.close             R2 window:control             Close a window
device.list              R0 device:read                List supported hardware devices
device.info              R0 device:read                Read details for one device
device.displays          R0 device:read                List displays and their modes
device.audio             R0 device:read                List audio input/output devices
device.bluetooth_scan    R0 device:read                Scan for Bluetooth devices
device.bluetooth_pair    R2 device:control             Pair a Bluetooth device
device.usb               R0 device:read                List USB devices
network.status           R0 network:read               Read connectivity, addresses, DNS and routes
network.list             R0 network:read               List network devices and connections
network.wifi_scan        R0 network:read               Scan for Wi-Fi networks
network.connect          R2 network:control            Connect to a Wi-Fi network (credentials stay in the OS secret store)
network.disconnect       R2 network:control            Disconnect the active network
network.vpn_list         R0 network:read               List configured VPN connections
network.vpn_connect      R2 network:control            Activate a configured VPN
diagnostics.network      R0 network:read               Distinguish link, address, route and DNS failures
storage.list             R0 storage:read               List block devices, filesystems and usage
storage.info             R0 storage:read               Read details for one block device
storage.mount            R3 storage:mount              Mount a removable device (OS authorization)
storage.unmount          R2 storage:mount              Unmount a removable device
storage.format           R3 storage:format             Format a device, destroying its contents (OS authorization)
storage.eject            R2 storage:mount              Safely eject a removable device
power.status             R0 power:read                 Read power source, battery and suspend capability
power.suspend            R3 power:control              Suspend the system
power.hibernate          R3 power:control              Hibernate the system
power.reboot             R3 power:control              Reboot the system
power.shutdown           R3 power:control              Shut down the system
power.brightness_get     R0 power:read                 Read display brightness
power.brightness_set     R2 power:control              Set display brightness
power.profile_set        R2 power:control              Select a power profile
settings.list            R0 settings:read              List supported settings keys
settings.get             R0 settings:read              Read a setting
settings.set             R2 settings:write             Change a setting (value validated against the key's schema)
settings.open            R1 settings:read              Open the Settings application at a page
settings.reset           R2 settings:write             Reset a setting to its default
file.list                R0 file:read                  List a directory
file.read                R0 file:read                  Read a text file
file.write               R2 file:write                 Create or overwrite a text file
file.mkdir               R2 file:write                 Create a directory
file.copy                R2 file:write                 Copy a file or directory
file.move                R2 file:write                 Move or rename a file or directory
file.delete              R3 file:delete                Delete a file or directory permanently
file.search              R0 file:read                  Search file names and text under a directory
file.info                R0 file:read                  Read file metadata
file.open                R1 file:read,app:launch       Open a file with its default application
update.check             R0 update:read                Check for updates without installing (contacts configured package sources)
update.apply             R3 update:apply               Install all pending updates (OS authorization)
recovery.list            R0 recovery:read              List recovery entries and previous kernels
recovery.create          R3 recovery:write             Create a restore point (OS authorization)
111 registered commands, catalogue version 1
```
