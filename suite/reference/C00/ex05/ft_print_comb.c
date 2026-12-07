#include <unistd.h>
void ft_print_comb(void)
{
    char d[6];
    int a;
    int b;
    int c;
    int first;
    d[3] = ',';
    d[4] = ' ';
    first = 1;
    a = 0;
    while (a <= 7)
    {
        b = a + 1;
        while (b <= 8)
        {
            c = b + 1;
            while (c <= 9)
            {
                if (!first)
                    write(1, d + 3, 2);
                first = 0;
                d[0] = '0' + a;
                d[1] = '0' + b;
                d[2] = '0' + c;
                write(1, d, 3);
                c++;
            }
            b++;
        }
        a++;
    }
    write(1, "\n", 1);
}
