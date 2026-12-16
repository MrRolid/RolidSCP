# A throwaway OpenSSH server on 127.0.0.1 for the load tests (sourced).
#
#   start_sshd DIR   keys, config and log in DIR; sets PORT, SSHD_PID, S=DIR
#                    and ROLIDSCP_BIG_SSH (port|user|client key|known_hosts)
#
# SSHD_SFTP_TRACE=1: OpenSSH's sftp-server instead of internal-sftp, every
# operation in DIR/sftp-trace.log with the time and the PID of its session
# (what an old session still did after the client connected again).
#
# SSHD_LISTEN_EXTRA="127.0.0.2 127.0.0.3": more addresses to listen on, with
# the same port (the ways of badnet.sh; 0.9.3).
#
# The caller stops it with `kill "$SSHD_PID"` (the PID it was started with).
start_sshd() {
  S=$1
  mkdir -p "$S"
  ssh-keygen -q -t ed25519 -N "" -f "$S/host"
  ssh-keygen -q -t ed25519 -N "" -f "$S/client"
  cp "$S/client.pub" "$S/authorized_keys"
  PORT=$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')
  local sftp=internal-sftp
  if [ -n "${SSHD_SFTP_TRACE:-}" ]; then
    sftp=$S/sftp-trace.sh
    cat >"$sftp" <<'SH'
#!/bin/bash
log=$(dirname "$0")/sftp-trace.log
exec /usr/lib/openssh/sftp-server -e -l INFO 2> >(while IFS= read -r l; do printf '%s %s %s\n' "$(date +%T.%N)" "$$" "$l"; done >>"$log")
SH
    chmod +x "$sftp"
  fi
  cat >"$S/sshd_config" <<CFG
Port $PORT
ListenAddress 127.0.0.1
$(for a in ${SSHD_LISTEN_EXTRA:-}; do echo "ListenAddress $a"; done)
HostKey $S/host
AuthorizedKeysFile $S/authorized_keys
PasswordAuthentication no
KbdInteractiveAuthentication no
UsePAM no
StrictModes no
PidFile $S/sshd.pid
Subsystem sftp $sftp
AllowUsers $(id -un)
MaxStartups 50
LogLevel INFO
CFG
  echo "[127.0.0.1]:$PORT $(cut -d' ' -f1,2 "$S/host.pub")" >"$S/known_hosts"
  /usr/sbin/sshd -D -e -f "$S/sshd_config" 2>"$S/sshd.log" &
  SSHD_PID=$!
  # Ready when it says so (a connection test could reach another program).
  for _ in $(seq 100); do grep -q "Server listening on 127.0.0.1 port $PORT" "$S/sshd.log" && break; sleep 0.1; done
  grep -q "Server listening on 127.0.0.1 port $PORT" "$S/sshd.log" || { echo "sshd did not start: $(cat "$S/sshd.log")" >&2; return 1; }
  export ROLIDSCP_BIG_SSH="$PORT|$(id -un)|$S/client|$S/known_hosts"
}
