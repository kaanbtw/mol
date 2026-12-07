#include <stdio.h>
void ft_div_mod(int a, int b, int *d, int *m);
int main(void){int d,m;ft_div_mod(14,3,&d,&m);printf("%d %d\n", d, m);ft_div_mod(-7,3,&d,&m);printf("%d %d\n", d, m);return 0;}
