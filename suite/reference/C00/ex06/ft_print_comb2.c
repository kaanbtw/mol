#include <unistd.h>
void ft_print_comb2(void)
{
    char buf[8];
    int a;
    int b;
    int first;
    first = 1;
    a = 0;
    while (a <= 98)
    {
        b = a + 1;
        while (b <= 99)
        {
            if (!first)
                write(1, ", ", 2);
            first = 0;
            buf[0] = '0' + a / 10;
            buf[1] = '0' + a % 10;
            buf[2] = ' ';
            buf[3] = '0' + b / 10;
            buf[4] = '0' + b % 10;
            write(1, buf, 5);
            b++;
        }
        a++;
    }
    write(1, "\n", 1);
}
