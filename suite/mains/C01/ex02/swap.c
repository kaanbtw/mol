#include <stdio.h>
void ft_swap(int *a, int *b);
int main(void){int a=1,b=2;ft_swap(&a,&b);printf("%d %d\n", a, b);ft_swap(&a,&a);printf("%d\n", a);return 0;}
