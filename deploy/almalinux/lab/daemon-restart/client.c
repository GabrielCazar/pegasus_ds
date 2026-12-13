#include <errno.h>
#include <stdio.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <unistd.h>

int main(int argc, char **argv) {
    if (argc != 3) return 2;
    int fd = socket(AF_UNIX, SOCK_STREAM, 0);
    struct sockaddr_un addr = {.sun_family = AF_UNIX, .sun_path = "/run/pegasusds/directory.sock"};
    if (fd < 0) return 3;
    if (connect(fd, (struct sockaddr *)&addr, sizeof(addr)) != 0)
        return errno == EACCES && strcmp(argv[2], "selinux") == 0 ? 0 : 4;
    if (strcmp(argv[2], "selinux") == 0) return 5;
    char request[96];
    int length = snprintf(request, sizeof(request), "1\tread_identity\t%s\n", argv[1]);
    if (strcmp(argv[2], "write") == 0)
        length = snprintf(request, sizeof(request), "1\tcreate_group\trebootprobe\n");
    if (strcmp(argv[2], "persisted") == 0)
        length = snprintf(request, sizeof(request), "1\tread_group\t1\n");
    if (length < 0 || (size_t)length >= sizeof(request) || write(fd, request, length) != length) return 6;
    char reply[1024];
    size_t count = 0;
    while (count < sizeof(reply) - 1) {
        ssize_t got = read(fd, reply + count, sizeof(reply) - 1 - count);
        if (got <= 0) return 7;
        count += got;
        if (reply[count - 1] == '\n') break;
    }
    reply[count] = 0;
    char *status = strchr(reply, '\t');
    if (!status || !(status = strchr(status + 1, '\t'))) return 8;
    if (strcmp(argv[2], "uid") == 0) return strcmp(status, "\tdenied\n") ? 9 : 0;
    if (strcmp(argv[2], "write") == 0) return strcmp(status, "\tcreated\t1\n") != 0;
    if (strcmp(argv[2], "persisted") == 0) return strcmp(status, "\tgroup\t1\trebootprobe\n") != 0;
    return strncmp(status, "\tidentity\t", 10) ? 10 : 0;
}
