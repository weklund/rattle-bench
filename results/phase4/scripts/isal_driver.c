/* ISA-L zlib driver with the same CLI as the other codec drivers.
 * DRIVER TASK LEVEL [SIZE FILE]..
 * stderr: nanoseconds length
 * stdout: coded bytes
 */
#include <isa-l/igzip_lib.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

#define ROOM (1 << 26)

static long now_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return ts.tv_sec * 1000000000L + ts.tv_nsec;
}

static size_t read_file(const char *path, unsigned char *buf) {
    int fd = open(path, O_RDONLY);
    if (fd < 0) {
        perror(path);
        exit(1);
    }
    ssize_t n = read(fd, buf, ROOM);
    if (n < 0 || close(fd) != 0) {
        perror("read");
        exit(1);
    }
    return (size_t)n;
}

int main(int argc, char **argv) {
    if (argc < 5) {
        fprintf(stderr, "usage: driver TASK LEVEL [SIZE FILE]..\n");
        return 1;
    }
    const char *task = argv[1];
    int level = atoi(argv[2]);
    if (level < ISAL_DEF_MIN_LEVEL) level = ISAL_DEF_MIN_LEVEL;
    if (level > ISAL_DEF_MAX_LEVEL) level = ISAL_DEF_MAX_LEVEL;

    unsigned char *input = aligned_alloc(64, ROOM);
    unsigned char *output = aligned_alloc(64, ROOM);
    unsigned char *level_buf = aligned_alloc(64, ISAL_DEF_LVL3_LARGE);
    if (!input || !output || !level_buf) {
        fprintf(stderr, "alloc failed\n");
        return 1;
    }
    memset(output, 1, ROOM);

    int compressing = strstr(task, "decompress") == NULL;
    for (int i = 3; i + 1 < argc; i += 2) {
        size_t length = read_file(argv[i + 1], input);
        long start = now_ns();
        size_t written = 0;
        if (compressing) {
            struct isal_zstream stream;
            isal_deflate_init(&stream);
            stream.next_in = input;
            stream.avail_in = (uint32_t)length;
            stream.next_out = output;
            stream.avail_out = ROOM;
            stream.level = (uint32_t)level;
            stream.level_buf = level_buf;
            stream.level_buf_size = ISAL_DEF_LVL3_LARGE;
            stream.gzip_flag = IGZIP_ZLIB;
            stream.end_of_stream = 1;
            stream.flush = FULL_FLUSH;
            if (isal_deflate_stateless(&stream) != COMP_OK) {
                fprintf(stderr, "isal compress failed\n");
                return 1;
            }
            written = stream.total_out;
        } else {
            struct inflate_state state;
            isal_inflate_init(&state);
            state.next_in = input;
            state.avail_in = (uint32_t)length;
            state.next_out = output;
            state.avail_out = ROOM;
            state.crc_flag = ISAL_ZLIB;
            if (isal_inflate_stateless(&state) != ISAL_DECOMP_OK) {
                fprintf(stderr, "isal decompress failed\n");
                return 1;
            }
            written = state.total_out;
        }
        long elapsed = now_ns() - start;
        if (write(1, output, written) != (ssize_t)written) {
            perror("write");
            return 1;
        }
        fprintf(stderr, "%ld %zu\n", elapsed, written);
    }
    return 0;
}
