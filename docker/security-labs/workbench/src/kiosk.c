/* kiosk.c  --  Lakeside Library check-in desk, part 2: a buffer overflow.
 *
 * Type your name and the desk greets you. The name is copied into a buffer
 * that is only 16 bytes long, with no length check -- the bug. A name that is
 * too long first changes the neighbouring variable `access`, and a longer one
 * overwrites the return address so the function returns into vault(), which
 * main() never calls. Written for the reverse-engineering lesson (12/06/05).
 *
 * There is no injected code and no secret: the flag is printed by a function
 * that is already in the program. Build with protections OFF inside the lab:
 *   gcc -g -O0 -fno-stack-protector -no-pie -o kiosk src/kiosk.c
 */
#include <stdio.h>
#include <string.h>
#include <unistd.h>

/* The staff vault. It is in the program, but main() never calls it. It prints
 * with the raw write() system call and _exit()s, so the flag always appears
 * and the program ends cleanly, whatever the stack looks like when we arrive. */
void vault(void)
{
    const char msg[] = "flag{lakeside_remembers_every_byte}\n";
    if (write(1, msg, sizeof msg - 1) < 0)
        _exit(2);
    _exit(0);
}

/* The check-in desk. */
void check_in(const char *visitor)
{
    char name[16];
    int access = 0;                 /* a neighbour of the buffer on the stack */

    strcpy(name, visitor);          /* copies until the 0 byte: no length check */

    if (access != 0)
        puts("(staff shortcut: vault open)");
    printf("Welcome to the Lakeside Library, %s.\n", name);
}

int main(int argc, char **argv)
{
    if (argc != 2) {
        printf("usage: %s NAME\n", argv[0]);
        return 2;
    }
    check_in(argv[1]);
    return 0;
}
