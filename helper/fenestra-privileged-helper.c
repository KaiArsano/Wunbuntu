/*
 * fenestra-privileged-helper — the narrow privileged boundary of the Fenestra
 * AI control plane (WUN-SVC-004, WUN-ARCH-003).
 *
 * This program is installed setuid root (mode 4750, group fenestra-privileged)
 * or invoked through pkexec on desktop systems. It exposes a FIXED set of
 * operations, validates every argument against strict whitelists and then
 * executes a fixed binary with a fixed argv via fork()+execv(). It never
 * invokes a shell, never evaluates environment variables from the caller, and
 * never accepts a command name from the caller. Each invocation is logged to
 * syslog with the calling uid and the operation (never argument secrets).
 *
 * Build: gcc -O2 -Wall -Wextra -static-pie? (plain dynamic is fine; the host
 * glibc is older than the Ubuntu 26.04 target glibc) — see image/build_image.py
 */
#define _GNU_SOURCE
#include <ctype.h>
#include <errno.h>
#include <fcntl.h>
#include <grp.h>
#include <limits.h>
#include <pwd.h>
#include <signal.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <syslog.h>
#include <sys/stat.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

#define MAX_ARGS 8
#define PRIV_GROUP "fenestra-privileged"
#define LOG_IDENT "fenestra-privileged-helper"

static void die(const char *fmt, ...) {
    va_list ap;
    va_start(ap, fmt);
    vfprintf(stderr, fmt, ap);
    fputc('\n', stderr);
    va_end(ap);
    exit(2);
}

static int valid_pkg(const char *s) {
    size_t n = strlen(s);
    if (n == 0 || n > 100) return 0;
    if (!isalnum((unsigned char)s[0])) return 0;
    for (size_t i = 0; i < n; i++) {
        unsigned char c = (unsigned char)s[i];
        if (!(islower(c) || isdigit(c) || (i > 0 && (c == '+' || c == '-' || c == '.')))) return 0;
    }
    return 1;
}

static int valid_unit(const char *s) {
    size_t n = strlen(s);
    if (n == 0 || n > 128 || s[0] == '-') return 0;
    for (size_t i = 0; i < n; i++) {
        unsigned char c = (unsigned char)s[i];
        if (!(isalnum(c) || c == '_' || c == '.' || c == '@' || c == '-')) return 0;
    }
    return strchr(s, '/') == NULL;
}

static int valid_user(const char *s) {
    size_t n = strlen(s);
    if (n == 0 || n > 32) return 0;
    if (!(islower((unsigned char)s[0]) || s[0] == '_')) return 0;
    for (size_t i = 0; i < n; i++) {
        unsigned char c = (unsigned char)s[i];
        if (!(islower(c) || isdigit(c) || c == '_' || c == '-')) return 0;
    }
    return strcmp(s, "root") != 0;
}

static int valid_device(const char *s) {
    /* /dev/sd[a-z]+[0-9]*, /dev/vd[a-z]+[0-9]*, /dev/nvme[0-9]+n[0-9]+p?[0-9]*, /dev/mmcblk[0-9]+p?[0-9]* */
    const char *p = NULL;
    if (strncmp(s, "/dev/sd", 7) == 0) p = s + 7;
    else if (strncmp(s, "/dev/vd", 7) == 0) p = s + 7;
    else if (strncmp(s, "/dev/nvme", 9) == 0) p = s + 9;
    else if (strncmp(s, "/dev/mmcblk", 11) == 0) p = s + 11;
    else if (strcmp(s, "/dev/sr0") == 0) return 1;
    else return 0;
    if (!*p) return 0;
    for (; *p; p++) {
        if (!isalnum((unsigned char)*p)) return 0;
    }
    return 1;
}

static int valid_mountpoint(const char *s) {
    size_t n = strlen(s);
    if (n < 8 || n >= 256) return 0;
    if (strncmp(s, "/media/", 7) != 0 && strncmp(s, "/mnt/", 5) != 0) return 0;
    if (strstr(s, "..")) return 0;
    for (size_t i = 0; i < n; i++) {
        unsigned char c = (unsigned char)s[i];
        if (!isgraph(c) || c == ' ') return 0;
    }
    return 1;
}

static int valid_fstype(const char *s) {
    return strcmp(s, "ext4") == 0 || strcmp(s, "vfat") == 0 || strcmp(s, "exfat") == 0 || strcmp(s, "auto") == 0;
}

static int valid_backlight(const char *s) {
    if (strlen(s) == 0 || strlen(s) > 64) return 0;
    for (const char *p = s; *p; p++) {
        if (!(isalnum((unsigned char)*p) || *p == '_')) return 0;
    }
    return 1;
}

static int caller_is_authorized(void) {
    /* The user must be a member of PRIV_GROUP; the broker (running as that
     * user) is the only intended caller. On desktop systems polkit provides
     * the interactive authorization in front of this program. */
    uid_t uid = getuid();
    struct passwd *pw = getpwuid(uid);
    if (!pw) return 0;
    int ngroups = 32;
    gid_t groups[32];
    if (getgrouplist(pw->pw_name, pw->pw_gid, groups, &ngroups) < 0) return 0;
    struct group *g = getgrnam(PRIV_GROUP);
    if (!g) return 0;
    for (int i = 0; i < ngroups; i++) {
        if (groups[i] == g->gr_gid) return 1;
    }
    return 0;
}

static void audit(const char *op) {
    openlog(LOG_IDENT, LOG_PID, LOG_AUTHPRIV);
    syslog(LOG_NOTICE, "uid=%u op=%s", (unsigned)getuid(), op);
    closelog();
}

/* Run a fixed binary with fixed arguments; never a shell. */
static int run(const char *path, ...) {
    const char *argv[MAX_ARGS + 2];
    int argc = 0;
    argv[argc++] = path;
    va_list ap;
    va_start(ap, path);
    const char *a;
    while ((a = va_arg(ap, const char *)) != NULL && argc < MAX_ARGS + 1) argv[argc++] = a;
    va_end(ap);
    argv[argc] = NULL;

    pid_t pid = fork();
    if (pid < 0) die("fork failed");
    if (pid == 0) {
        /* Minimal, predictable environment. */
        char *env[] = {"PATH=/usr/sbin:/usr/bin:/sbin:/bin", "LC_ALL=C.UTF-8", "DEBIAN_FRONTEND=noninteractive", NULL};
        execve(path, (char *const *)argv, env);
        _exit(127);
    }
    int status = 0;
    if (waitpid(pid, &status, 0) < 0) die("waitpid failed");
    return WIFEXITED(status) ? WEXITSTATUS(status) : 128 + WTERMSIG(status);
}

static void write_file(const char *path, const char *value) {
    int fd = open(path, O_WRONLY | O_CLOEXEC);
    if (fd < 0) die("cannot open %s: %s", path, strerror(errno));
    if (write(fd, value, strlen(value)) < 0) die("cannot write %s: %s", path, strerror(errno));
    close(fd);
}

static void read_line(const char *path, char *buf, size_t n) {
    int fd = open(path, O_RDONLY | O_CLOEXEC);
    if (fd < 0) die("cannot open %s", path);
    ssize_t r = read(fd, buf, n - 1);
    if (r < 0) r = 0;
    buf[r] = '\0';
    for (ssize_t i = 0; i < r; i++) {
        if (buf[i] == '\n') { buf[i] = '\0'; break; }
    }
    close(fd);
}

int main(int argc, char **argv) {
    if (argc < 3 || strcmp(argv[1], "--approval") != 0 || strlen(argv[2]) < 8 || strlen(argv[2]) > 64) {
        die("usage: %s --approval <nonce> <operation> [args]", argv[0]);
    }
    const char *nonce = argv[2]; /* informational: the broker already bound it */
    (void)nonce;
    const char *op = argv[3];
    int rest = argc - 4;

    if (geteuid() != 0) die("not setuid root; install mode 4750 root:" PRIV_GROUP);
    if (!caller_is_authorized()) {
        audit("denied-unauthorized-caller");
        die("caller is not authorized for privileged operations");
    }
    audit(op);

    if (strcmp(op, "poweroff") == 0 && rest == 0) return run("/usr/bin/systemctl", "poweroff", NULL);
    if (strcmp(op, "reboot") == 0 && rest == 0) return run("/usr/bin/systemctl", "reboot", NULL);
    if (strcmp(op, "suspend") == 0 && rest == 0) return run("/usr/bin/systemctl", "suspend", NULL);
    if (strcmp(op, "hibernate") == 0 && rest == 0) return run("/usr/bin/systemctl", "hibernate", NULL);
    if (strcmp(op, "apt-install") == 0 && rest == 1 && valid_pkg(argv[4]))
        return run("/usr/bin/apt-get", "install", "-y", "--", argv[4], NULL);
    if (strcmp(op, "apt-remove") == 0 && rest == 1 && valid_pkg(argv[4]))
        return run("/usr/bin/apt-get", "remove", "-y", "--", argv[4], NULL);
    if (strcmp(op, "apt-upgrade") == 0 && rest == 0)
        return run("/usr/bin/apt-get", "update", (char *)NULL) || run("/usr/bin/apt-get", "upgrade", "-y", NULL);
    if (strncmp(op, "systemctl-", 10) == 0 && rest == 1 && valid_unit(argv[4])) {
        const char *action = op + 10;
        if (strcmp(action, "start") != 0 && strcmp(action, "stop") != 0 && strcmp(action, "restart") != 0) die("bad action");
        return run("/usr/bin/systemctl", action, "--", argv[4], NULL);
    }
    if (strcmp(op, "user-add") == 0 && rest == 1 && valid_user(argv[4]))
        return run("/usr/sbin/useradd", "-m", "-s", "/bin/bash", "--", argv[4], NULL);
    if (strcmp(op, "user-delete") == 0 && rest == 1 && valid_user(argv[4]))
        return run("/usr/sbin/userdel", "-r", "--", argv[4], NULL);
    if (strcmp(op, "mount") == 0 && rest == 3 && valid_device(argv[4]) && valid_mountpoint(argv[5]) && valid_fstype(argv[6])) {
        if (mkdir(argv[5], 0755) < 0 && errno != EEXIST) die("mkdir failed");
        return run("/usr/bin/mount", "-t", argv[6], "-o", "nosuid,nodev", "--", argv[4], argv[5], NULL);
    }
    if (strcmp(op, "umount") == 0 && rest == 1 && valid_device(argv[4]))
        return run("/usr/bin/umount", "--", argv[4], NULL);
    if (strcmp(op, "format") == 0 && rest == 2 && valid_device(argv[4]) && valid_fstype(argv[5])) {
        const char *mkfs = strcmp(argv[5], "vfat") == 0 ? "/usr/sbin/mkfs.vfat" : "/usr/sbin/mkfs.ext4";
        return run(mkfs, "--", argv[4], NULL);
    }
    if (strcmp(op, "brightness") == 0 && rest == 2 && valid_backlight(argv[4])) {
        char path[256], maxs[32];
        snprintf(path, sizeof path, "/sys/class/backlight/%s/max_brightness", argv[4]);
        read_line(path, maxs, sizeof maxs);
        long max = strtol(maxs, NULL, 10);
        long pct = strtol(argv[5], NULL, 10);
        if (max <= 0 || pct < 0 || pct > 100) die("bad brightness range");
        char val[32];
        snprintf(val, sizeof val, "%ld\n", max * pct / 100);
        snprintf(path, sizeof path, "/sys/class/backlight/%s/brightness", argv[4]);
        write_file(path, val);
        return 0;
    }
    audit("denied-unknown-operation");
    die("unknown or malformed privileged operation");
    return 2;
}
