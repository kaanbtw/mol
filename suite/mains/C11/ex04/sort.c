#include <stdio.h>
int ft_is_sort(int *tab, int length, int (*f)(int, int));
static int cmp(int a, int b){ return (a > b) - (a < b); }
int main(void){
    int s[] = {1, 2, 2, 5};
    int u[] = {1, 3, 2};
    int one[] = {4};
    printf("%d\n%d\n%d\n%d\n", ft_is_sort(s, 4, cmp), ft_is_sort(u, 3, cmp), ft_is_sort(one, 1, cmp), ft_is_sort(one, 0, cmp));
    return 0;
}
