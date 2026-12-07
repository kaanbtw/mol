#include <stdio.h>
#include <stdlib.h>
int *ft_range(int min, int max);
int main(void){
    int *p = ft_range(0, 3);
    int *n = ft_range(-2, 1);
    printf("%d %d %d\n", p[0], p[1], p[2]);
    printf("%d %d %d\n", n[0], n[1], n[2]);
    printf("%d\n", ft_range(5, 5) == 0);
    printf("%d\n", ft_range(3, 1) == 0);
    free(p);
    free(n);
    return 0;
}
