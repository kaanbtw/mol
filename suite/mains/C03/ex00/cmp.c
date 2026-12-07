#include <stdio.h>
int ft_strcmp(char *a, char *b);
static int sgn(int n){return n<0?-1:n>0?1:0;}
int main(void){
    printf("%d\n", sgn(ft_strcmp("abc","abc")));
    printf("%d\n", sgn(ft_strcmp("abc","abd")));
    printf("%d\n", sgn(ft_strcmp("abd","abc")));
    printf("%d\n", sgn(ft_strcmp("","a")));
    printf("%d\n", sgn(ft_strcmp("","")));
    return 0;
}
