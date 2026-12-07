#include <stdio.h>
#include <stdlib.h>
int ft_ultimate_range(int **range, int min, int max);
int main(void){
    int *p = 0;
    int n = ft_ultimate_range(&p, 0, 3);
    printf("%d %d %d %d\n", n, p[0], p[1], p[2]);
    free(p);
    p = (int *)1;
    n = ft_ultimate_range(&p, 2, 2);
    printf("%d %d\n", n, p == 0);
    return 0;
}
