/* gate.c  --  Lakeside Library staff kiosk, part 1: a code check.
 *
 * Type today's staff code to unlock the kiosk. The code is not stored as a
 * string anywhere, so `strings` will not reveal it; you reconstruct it from
 * the disassembly. Written for the reverse-engineering lesson (12/06/05).
 * Nothing here is a real secret. Build inside the lab's workbench container.
 */
#include <stdio.h>

int check_code(const char *code)
{
    if (code[0] != 'L') return 0;
    if (code[1] != 'I') return 0;
    if (code[2] != 'B') return 0;
    if (code[3] != '-') return 0;
    if (code[4] != '2') return 0;
    if (code[5] != '6') return 0;
    if (code[6] != '\0') return 0;   /* exactly six characters, nothing after */
    return 1;
}

int main(int argc, char **argv)
{
    if (argc != 2) {
        printf("usage: %s CODE\n", argv[0]);
        return 2;
    }
    if (check_code(argv[1])) {
        printf("Access granted. Welcome, staff.\n");
        return 0;
    }
    printf("Access denied.\n");
    return 1;
}
