#!/usr/bin/env bash
#
# PeerHost Setup Script
# Installs and configures the mDNS resolver so .local names work system-wide.
#
# Usage:
#   ./setup.sh
#
# Run as a regular user. The script will use sudo when it needs root.

set -e

# ───────────────────────── Colors ─────────────────────────
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
CYAN='\033[0;36m'
BOLD='\033[1m'
NC='\033[0m'

info()    { echo -e "${CYAN}[info]${NC}  $1"; }
ok()      { echo -e "${GREEN}[ok]${NC}    $1"; }
warn()    { echo -e "${YELLOW}[warn]${NC}  $1"; }
error()   { echo -e "${RED}[error]${NC} $1" >&2; }
header()  { echo -e "\n${BOLD}${BLUE}==>${NC} ${BOLD}$1${NC}\n"; }

# ───────────────────────── Preflight ─────────────────────────
header "PeerHost Setup"

if [[ "$EUID" -eq 0 ]]; then
    error "Do not run this script as root. It will use sudo when needed."
    exit 1
fi

# ───────────────────────── Detect OS ─────────────────────────
detect_os() {
    if [[ "$(uname)" == "Darwin" ]]; then
        echo "macos"
    elif [[ -f /etc/os-release ]]; then
        # shellcheck disable=SC1091
        . /etc/os-release
        case "$ID" in
            arch|manjaro|endeavouros|cachyos|garuda) echo "arch" ;;
            ubuntu|debian|pop|linuxmint|raspbian)    echo "debian" ;;
            fedora|rhel|centos|rocky|almalinux)      echo "fedora" ;;
            opensuse*|sles)                           echo "suse" ;;
            alpine)                                   echo "alpine" ;;
            *)                                        echo "unknown" ;;
        esac
    else
        echo "unknown"
    fi
}

OS=$(detect_os)
info "Detected OS: ${BOLD}$OS${NC}"

# ───────────────────────── macOS ─────────────────────────
if [[ "$OS" == "macos" ]]; then
    ok "macOS has mDNS (Bonjour) built in. No setup needed."
    info "You can already resolve .local names."
    exit 0
fi

# ───────────────────────── Check existing ─────────────────────────
header "Checking current state"

if systemctl is-active --quiet avahi-daemon 2>/dev/null; then
    ok "avahi-daemon is already running."
    AVAHI_RUNNING=1
else
    warn "avahi-daemon is not running."
    AVAHI_RUNNING=0
fi

if command -v avahi-resolve >/dev/null 2>&1; then
    ok "avahi-resolve is installed."
    AVAHI_INSTALLED=1
else
    warn "avahi-resolve is not installed."
    AVAHI_INSTALLED=0
fi

if [[ -f /etc/nsswitch.conf ]] && grep -qE '^hosts:.*mdns' /etc/nsswitch.conf; then
    ok "nsswitch.conf already has mdns configured."
    NSS_CONFIGURED=1
else
    warn "nsswitch.conf does not have mdns configured."
    NSS_CONFIGURED=0
fi

# ───────────────────────── Install ─────────────────────────
header "Installing packages"

case "$OS" in
    arch)
        info "Running: sudo pacman -S --needed avahi nss-mdns"
        sudo pacman -S --needed --noconfirm avahi nss-mdns
        ;;
    debian)
        info "Running: sudo apt-get install -y avahi-daemon libnss-mdns"
        sudo apt-get update
        sudo apt-get install -y avahi-daemon libnss-mdns
        ;;
    fedora)
        info "Running: sudo dnf install -y avahi nss-mdns"
        sudo dnf install -y avahi nss-mdns
        ;;
    suse)
        info "Running: sudo zypper install -y avahi nss-mdns"
        sudo zypper install -y avahi nss-mdns
        ;;
    alpine)
        info "Running: sudo apk add avahi dbus"
        sudo apk add avahi dbus
        ;;
    unknown|*)
        error "Unsupported or unrecognized distribution."
        error "Please install avahi + nss-mdns manually, then configure /etc/nsswitch.conf"
        exit 1
        ;;
esac

ok "Packages installed."

# ───────────────────────── Configure nsswitch.conf ─────────────────────────
header "Configuring /etc/nsswitch.conf"

NSSWITCH=/etc/nsswitch.conf

if [[ ! -f "$NSSWITCH" ]]; then
    error "$NSSWITCH does not exist."
    exit 1
fi

if grep -qE '^hosts:.*mdns_minimal' "$NSSWITCH"; then
    ok "nsswitch.conf already has mdns_minimal configured. Skipping."
else
    info "Backing up $NSSWITCH to ${NSSWITCH}.peerhost-backup"
    sudo cp -n "$NSSWITCH" "${NSSWITCH}.peerhost-backup" 2>/dev/null || true

    info "Adding mdns_minimal to the hosts: line"
    # Insert "mdns_minimal [NOTFOUND=return]" before "resolve", "dns", or "files"
    sudo sed -i -E \
        's/^(hosts:[[:space:]]*)(.*)(\bresolve\b|\bdns\b|\bfiles\b)/\1mdns_minimal [NOTFOUND=return] \2\3/' \
        "$NSSWITCH"

    # Verify the edit
    if grep -qE '^hosts:.*mdns_minimal' "$NSSWITCH"; then
        ok "nsswitch.conf updated successfully."
    else
        error "Failed to update $NSSWITCH automatically."
        error "Please add 'mdns_minimal [NOTFOUND=return]' to the 'hosts:' line manually."
        error "Example: hosts: mymachines mdns_minimal [NOTFOUND=return] resolve [!UNAVAIL=return] files myhostname dns"
        exit 1
    fi
fi

# ───────────────────────── Start avahi-daemon ─────────────────────────
header "Starting avahi-daemon"

if command -v systemctl >/dev/null 2>&1; then
    info "Enabling and starting avahi-daemon via systemd"
    sudo systemctl enable --now avahi-daemon
    if systemctl is-active --quiet avahi-daemon; then
        ok "avahi-daemon is running."
    else
        error "avahi-daemon failed to start."
        exit 1
    fi
else
    warn "systemd not found. Start avahi-daemon manually for your init system."
fi

# ───────────────────────── Open firewall (best effort) ─────────────────────────
header "Firewall"

if command -v ufw >/dev/null 2>&1 && sudo ufw status | grep -q "Status: active"; then
    info "Allowing mDNS (UDP 5353) through ufw"
    sudo ufw allow 5353/udp >/dev/null
    ok "ufw rule added."
elif command -v firewall-cmd >/dev/null 2>&1 && sudo firewall-cmd --state 2>/dev/null | grep -q running; then
    info "Allowing mDNS service through firewalld"
    sudo firewall-cmd --permanent --add-service=mdns >/dev/null
    sudo firewall-cmd --reload >/dev/null
    ok "firewalld rule added."
else
    info "No active firewall detected (or iptables direct). Skipping."
fi

# ───────────────────────── Verify ─────────────────────────
header "Verifying"

HOSTNAME_LOCAL="$(hostname).local"
info "Trying to resolve: $HOSTNAME_LOCAL"

if avahi-resolve --name "$HOSTNAME_LOCAL" 2>/dev/null | grep -q "$HOSTNAME_LOCAL"; then
    RESOLVED=$(avahi-resolve --name "$HOSTNAME_LOCAL" | awk '{print $2}')
    ok "Resolved $HOSTNAME_LOCAL → $RESOLVED"
else
    warn "Could not resolve $HOSTNAME_LOCAL via avahi-resolve."
    warn "This may still work for PeerHost. Try starting a site and curling it."
fi

# ───────────────────────── Done ─────────────────────────
header "Setup complete"

cat <<EOF
${GREEN}Ready to host.${NC}

Try it now:

  ${BOLD}1.${NC} Start a PeerHost server (in one terminal):
       ${CYAN}./target/debug/peerhost serve /path/to/your/site --name mysite${NC}

  ${BOLD}2.${NC} Open in any browser on the same WiFi:
       ${CYAN}http://mysite.local:8080${NC}

  ${BOLD}3.${NC} Or verify from another terminal:
       ${CYAN}curl http://mysite.local:8080/${NC}
       ${CYAN}avahi-resolve --name mysite.local${NC}

Backup of original nsswitch.conf saved to: ${NSSWITCH}.peerhost-backup

If something looks off, check:
  ${CYAN}systemctl status avahi-daemon${NC}
  ${CYAN}cat /etc/nsswitch.conf | grep hosts:${NC}
EOF
