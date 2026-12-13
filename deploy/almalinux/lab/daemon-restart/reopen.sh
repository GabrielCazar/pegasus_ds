#!/bin/bash
set -Eeuo pipefail
trap 'echo PEGASUS_SECOND_BOOT_EXIT=1; journalctl -u pegasusd -n 25 --no-pager; systemctl --no-block poweroff' ERR
systemctl disable pegasus-reopen-test.service
test "$(getenforce)" = Enforcing
test ! -e /dev/mapper/pegasuslab
cryptsetup open --key-file /root/pegasus-lab-unlock.key /dev/vdb pegasuslab
mount /dev/mapper/pegasuslab /srv/pegasusds
systemctl daemon-reload
systemctl start pegasusd
for i in {1..10}; do test ! -S /run/pegasusds/directory.sock || break; sleep 1; done
pid=$(systemctl show -p MainPID --value pegasusd)
ps -p "$pid" -o label= | grep -Fx system_u:system_r:pegasusd_t:s0
id=$(cat /root/pegasus-lab-operator)
systemd-run --quiet --wait --collect -p User=pegasusds -p Group=pegasusds \
  -p SELinuxContext=system_u:system_r:labclient_t:s0 /usr/local/bin/labclient "$id" persisted
echo PASS_DAEMON_REOPEN_AUTHENTICATED_AFTER_REBOOT
systemctl stop srv-pegasusds.mount
cryptsetup close pegasuslab
echo PEGASUS_SECOND_BOOT_EXIT=0
systemctl --no-block poweroff
