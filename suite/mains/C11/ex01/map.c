#include <stdio.h>
#include <stdlib.h>
int *ft_map(int *tab, int length, int (*f)(int));
static int twice(int n){ return n * 2; }
int main(void){
    int a[] = {1, -2, 4};
    int *r = ft_map(a, 3, twice);
    printf("%d %d %d\n", r[0], r[1], r[2]);
    free(r);
    return 0;
}
