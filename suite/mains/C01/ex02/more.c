#include <stdio.h>
void ft_swap(int *a, int *b);

int main(void)
{
    int a0=0, b0=1; ft_swap(&a0, &b0); printf("%d %d\n", a0, b0);
    int a1=5, b1=5; ft_swap(&a1, &b1); printf("%d %d\n", a1, b1);
    int a2=-3, b2=9; ft_swap(&a2, &b2); printf("%d %d\n", a2, b2);
    int a3=-1, b3=0; ft_swap(&a3, &b3); printf("%d %d\n", a3, b3);
    int a4=2147483647, b4=-2147483647; ft_swap(&a4, &b4); printf("%d %d\n", a4, b4);
    return 0;
}
