// A name that is longer than its room. The program says where it crashed, as a debugger would.
// For the names of the registers.
#define _GNU_SOURCE
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ucontext.h>
#include <unistd.h>

void win(void) {
    const char *flag = getenv("FLAG");
    if (!flag) flag = "no flag is set";
    (void)!write(1, flag, strlen(flag));
    (void)!write(1, "\n", 1);
    _exit(0);
}

static void crashed(int number, siginfo_t *info, void *context) {
    ucontext_t *at = context;
    (void)number;
    (void)info;
#if defined(__x86_64__)
    // `ret` refuses an address that no program has, and leaves it on the stack.
    unsigned long place = *(unsigned long *)at->uc_mcontext.gregs[REG_RSP];
#elif defined(__aarch64__)
    // `ret` goes to what is in this register, and the processor drops the highest byte of it.
    unsigned long place = at->uc_mcontext.regs[30];
#else
#error "say here where this processor keeps the address that it went to"
#endif
    char line[64];
    int size = snprintf(line, sizeof line, "crashed at %#lx\n", place);
    (void)!write(1, line, size);
    _exit(1);
}

__attribute__((noinline)) static void ask(char *name) {
    printf("your name: ");
    (void)!read(0, name, 256);
}

__attribute__((noinline)) static void greet(void) {
    char name[64];
    ask(name);
    printf("hello %.8s\n", name);
}

int main(void) {
    struct sigaction action = {.sa_sigaction = crashed, .sa_flags = SA_SIGINFO};
    sigaction(SIGSEGV, &action, NULL);
    sigaction(SIGBUS, &action, NULL);
    setvbuf(stdout, NULL, _IONBF, 0);
    greet();
    return 0;
}
