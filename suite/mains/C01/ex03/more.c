#include <stdio.h>
void ft_div_mod(int a, int b, int *d, int *m);

int main(void)
{
    int d0, m0; ft_div_mod(10, 3, &d0, &m0); printf("%d %d\n", d0, m0);
    int d1, m1; ft_div_mod(10, -3, &d1, &m1); printf("%d %d\n", d1, m1);
    int d2, m2; ft_div_mod(-10, 3, &d2, &m2); printf("%d %d\n", d2, m2);
    int d3, m3; ft_div_mod(-10, -3, &d3, &m3); printf("%d %d\n", d3, m3);
    int d4, m4; ft_div_mod(0, 5, &d4, &m4); printf("%d %d\n", d4, m4);
    int d5, m5; ft_div_mod(7, 7, &d5, &m5); printf("%d %d\n", d5, m5);
    int d6, m6; ft_div_mod(-8, 3, &d6, &m6); printf("%d %d\n", d6, m6);
    int d7, m7; ft_div_mod(2147483647, 10, &d7, &m7); printf("%d %d\n", d7, m7);
    int d8, m8; ft_div_mod(-2147483647, -1, &d8, &m8); printf("%d %d\n", d8, m8);
    return 0;
}
