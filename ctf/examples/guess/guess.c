// Thinks of a number, and says of each guess whether it is higher or lower. Serves one after the
// other on a port of its choice, which it prints, and a guess too many ends the connection.
#include <arpa/inet.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/random.h>
#include <sys/socket.h>
#include <unistd.h>

static void play(FILE *in, FILE *out) {
    for (int round = 1; round <= 5; round++) {
        unsigned number;
        if (getrandom(&number, sizeof number, 0) != sizeof number) return;
        number %= 1000000;
        fprintf(out, "round %d: a number below 1000000\n", round);
        for (int left = 20;; left--) {
            unsigned guess;
            if (left == 0) {
                fprintf(out, "too many guesses\n");
                return;
            }
            fprintf(out, "guess: ");
            fflush(out);
            if (fscanf(in, "%u", &guess) != 1) return;
            if (guess == number) break;
            fprintf(out, guess < number ? "higher\n" : "lower\n");
        }
        fprintf(out, "right\n");
    }
    const char *flag = getenv("FLAG");
    fprintf(out, "the flag is %s\n", flag ? flag : "not set");
}

int main(void) {
    struct sockaddr_in place = {.sin_family = AF_INET, .sin_addr.s_addr = htonl(INADDR_LOOPBACK)};
    socklen_t size = sizeof place;
    int door = socket(AF_INET, SOCK_STREAM, 0);
    if (bind(door, (struct sockaddr *)&place, size) || listen(door, 8)
        || getsockname(door, (struct sockaddr *)&place, &size)) {
        perror("guess");
        return 1;
    }
    printf("port %d\n", ntohs(place.sin_port));
    fflush(stdout);
    for (;;) {
        int one = accept(door, NULL, NULL);
        if (one < 0) return 1;
        FILE *in = fdopen(one, "r"), *out = fdopen(dup(one), "w");
        play(in, out);
        fclose(in);
        fclose(out);
    }
}
