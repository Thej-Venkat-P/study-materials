/* kiosk_fixed.c  --  the repaired check-in desk.
 *
 * One question before the copy: does the name fit? A name that is too long is
 * refused, so it can neither change `access` nor reach the return address.
 * Build it with the hardening options on (see the lesson):
 *   gcc -O2 -D_FORTIFY_SOURCE=3 -fstack-protector-strong -fPIE -pie \
 *       -Wl,-z,noexecstack -Wl,-z,relro -Wl,-z,now -o kiosk_fixed src/kiosk_fixed.c
 */
#include <stdio.h>
#include <string.h>
#include <unistd.h>

void vault(void)
{
    const char msg[] = "flag{lakeside_remembers_every_byte}\n";
    if (write(1, msg, sizeof msg - 1) < 0)
        _exit(2);
    _exit(0);
}

void check_in(const char *visitor)
{
    char name[16];
    int access = 0;

    if (strlen(visitor) >= sizeof name) {     /* the fix: check before you copy */
        printf("Sorry, that name is too long for the desk.\n");
        return;
    }
    strcpy(name, visitor);                    /* now known to fit */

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
