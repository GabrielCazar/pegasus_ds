set -Eeuo pipefail
trap 'systemctl status pegasusd --no-pager || :; journalctl -u pegasusd --no-pager -n 25 || :; ausearch -m AVC,USER_AVC -ts boot | tail -35 || :; dmesg | grep "avc: " | tail -20 || :; echo FAIL_LINE=$LINENO' ERR
cat /etc/almalinux-release
uname -r
test "$(getenforce)" = Enforcing
echo PASS_ENFORCING
rpmkeys --import /etc/pki/rpm-gpg/RPM-GPG-KEY-AlmaLinux-9
rpmkeys --checksig /mnt/lab/rpms/*.rpm
dnf -y --disablerepo='*' install /mnt/lab/rpms/*.rpm
rpmkeys --import /etc/pki/rpm-gpg/RPM-GPG-KEY-AlmaLinux-9
rpmkeys --checksig /mnt/lab/cryptsetup.rpm
rpm -q cryptsetup || rpm -i /mnt/lab/cryptsetup.rpm
mkdir /run/pegasus-policy
cd /run/pegasus-policy
cp /mnt/lab/pegasusd.{te,fc,if} .
make -f /usr/share/selinux/devel/Makefile pegasusd.pp
semodule -i pegasusd.pp
echo PASS_MODULE_LOADED
install -m 755 /mnt/lab/pegasusd /usr/local/bin/
install -m 755 /mnt/lab/libsqlite3.so.0 /usr/local/lib64/
echo /usr/local/lib64 > /etc/ld.so.conf.d/pegasus-lab.conf
ldconfig
restorecon -v /usr/local/bin/pegasusd /usr/local/lib64/libsqlite3.so.0
test "$(blockdev --getsize64 /dev/vdb)" = 1073741824
umask 077
openssl rand 64 > /root/pegasus-lab-unlock.key
cryptsetup luksFormat --batch-mode --type luks2 --key-file /root/pegasus-lab-unlock.key /dev/vdb
cryptsetup open --key-file /root/pegasus-lab-unlock.key /dev/vdb pegasuslab
mkfs.ext4 -q -E nodiscard /dev/mapper/pegasuslab
mkdir -p /srv/pegasusds /etc/pegasusds
mount /dev/mapper/pegasuslab /srv/pegasusds
useradd --system pegasusds
chown pegasusds: /srv/pegasusds
chmod 700 /srv/pegasusds
restorecon -Rv /srv/pegasusds
uuid=$(cryptsetup luksUUID /dev/vdb)
id=$(runuser -u pegasusds -- pegasusd bootstrap /srv/pegasusds "$uuid" operator | awk '{print $NF}')
printf 'PEGASUS_LUKS_UUID=%s\nPEGASUS_UID_BINDINGS=%s=%s\n' "$uuid" "$(id -u pegasusds)" "$id" > /etc/pegasusds/pegasusd.env
install -m 644 /mnt/lab/pegasusd.service /etc/systemd/system/
systemctl daemon-reload
systemctl daemon-reload
systemctl start pegasusd
sleep 2
ls -Zd /run/pegasusds; matchpathcon /run/pegasusds /var/run/pegasusds /usr/local/bin/pegasusd
for i in {1..5}; do test ! -S /run/pegasusds/directory.sock || break; sleep 1; done
test -S /run/pegasusds/directory.sock
pid=$(systemctl show -p MainPID --value pegasusd)
ps -p "$pid" -o label= | grep -Fx system_u:system_r:pegasusd_t:s0
ls -Zd /srv/pegasusds /run/pegasusds /run/pegasusds/directory.sock
echo PASS_UNIT_ENFORCING
cp /mnt/lab/labclient.{te,fc} .
install -m 644 /mnt/lab/pegasusd.if /usr/share/selinux/devel/include/services/
make -f /usr/share/selinux/devel/Makefile labclient.pp
semodule -i labclient.pp
install -m 755 /mnt/lab/client /usr/local/bin/labclient
install -m 755 /mnt/lab/client /usr/local/bin/labblocked
restorecon -v /usr/local/bin/labclient /usr/local/bin/labblocked
useradd --system --gid pegasusds pegasus-test-uid
run_client() {
  systemd-run --quiet --wait --collect -p "User=$1" -p Group=pegasusds \
    -p "SELinuxContext=system_u:system_r:$2:s0" -p StandardOutput=null \
    -p StandardError=null "/usr/local/bin/$3" "$id" "$4"
}
run_client pegasusds labclient_t labclient allowed
echo PASS_AUTHORIZED_IPC
run_client pegasusds labclient_t labclient write
run_client pegasusds labclient_t labclient persisted
echo PASS_DAEMON_COMMIT
run_client pegasusds labblocked_t labblocked selinux
echo PASS_SELINUX_DENIAL_SAME_UID
run_client pegasus-test-uid labclient_t labclient uid
echo PASS_DAEMON_DENIAL_OTHER_UID
systemctl daemon-reload
systemctl stop srv-pegasusds.mount
test "$(systemctl show -p ActiveState --value pegasusd)" = inactive
test ! -S /run/pegasusds/directory.sock
if mountpoint -q /srv/pegasusds; then exit 1; fi
test ! -d /run/pegasusds
echo PASS_MOUNT_BIND
cryptsetup close pegasuslab
test ! -e /dev/mapper/pegasuslab
install -m 700 /mnt/lab/reopen.sh /root/pegasus-lab-reopen.sh
printf '%s\n' "$id" > /root/pegasus-lab-operator
cat > /etc/systemd/system/pegasus-reopen-test.service <<'UNIT'
[Unit]
Description=Pegasus DS test after reboot
After=local-fs.target

[Service]
Type=oneshot
ExecStart=/bin/bash /root/pegasus-lab-reopen.sh
StandardOutput=tty
StandardError=tty
TTYPath=/dev/ttyS0

[Install]
WantedBy=multi-user.target
UNIT
systemctl enable pegasus-reopen-test.service
