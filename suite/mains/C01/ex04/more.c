#include <stdio.h>
void ft_ultimate_div_mod(int *a, int *b);

int main(void)
{
    int a0=10, b0=3; ft_ultimate_div_mod(&a0, &b0); printf("%d %d\n", a0, b0);
    int a1=10, b1=-3; ft_ultimate_div_mod(&a1, &b1); printf("%d %d\n", a1, b1);
    int a2=-10, b2=3; ft_ultimate_div_mod(&a2, &b2); printf("%d %d\n", a2, b2);
    int a3=-10, b3=-3; ft_ultimate_div_mod(&a3, &b3); printf("%d %d\n", a3, b3);
    int a4=0, b4=5; ft_ultimate_div_mod(&a4, &b4); printf("%d %d\n", a4, b4);
    int a5=7, b5=7; ft_ultimate_div_mod(&a5, &b5); printf("%d %d\n", a5, b5);
    int a6=-8, b6=3; ft_ultimate_div_mod(&a6, &b6); printf("%d %d\n", a6, b6);
    int a7=2147483647, b7=10; ft_ultimate_div_mod(&a7, &b7); printf("%d %d\n", a7, b7);
    int a8=-2147483647, b8=-1; ft_ultimate_div_mod(&a8, &b8); printf("%d %d\n", a8, b8);
    return 0;
}
