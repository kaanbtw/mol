#include <stdio.h>
int ft_is_sort(int *tab, int length, int (*f)(int, int));
static int cmp(int a, int b){return (a>b)-(a<b);}
int main(void){
    int a0[]={1,2,3}; printf("%d\n", ft_is_sort(a0, 3, cmp));
    int a1[]={3,2,1}; printf("%d\n", ft_is_sort(a1, 3, cmp));
    int a2[]={1,1,1}; printf("%d\n", ft_is_sort(a2, 3, cmp));
    int a3[]={1}; printf("%d\n", ft_is_sort(a3, 1, cmp));
    printf("%d\n", ft_is_sort(0, 0, cmp));
    int a5[]={1,3,2,4}; printf("%d\n", ft_is_sort(a5, 4, cmp));
    int a6[]={0,2,2,9}; printf("%d\n", ft_is_sort(a6, 4, cmp));
    int a7[]={-2,-1,0}; printf("%d\n", ft_is_sort(a7, 3, cmp));
    int a8[]={5,4}; printf("%d\n", ft_is_sort(a8, 2, cmp));
return 0;}
