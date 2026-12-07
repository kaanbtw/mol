#include <stdio.h>
int ft_strcmp(char *a, char *b);
static int sgn(int n){return n<0?-1:n>0?1:0;}
int main(void){
    printf("%d\n", sgn(ft_strcmp("abc", "abc")));
    printf("%d\n", sgn(ft_strcmp("abc", "abd")));
    printf("%d\n", sgn(ft_strcmp("abd", "abc")));
    printf("%d\n", sgn(ft_strcmp("", "")));
    printf("%d\n", sgn(ft_strcmp("", "a")));
    printf("%d\n", sgn(ft_strcmp("a", "")));
    printf("%d\n", sgn(ft_strcmp("abc", "ab")));
    printf("%d\n", sgn(ft_strcmp("ab", "abc")));
    printf("%d\n", sgn(ft_strcmp("A", "a")));
    char hi[2]; char lo[2];
    hi[0]=(char)255; hi[1]=0; lo[0]=1; lo[1]=0;
    printf("%d\n", sgn(ft_strcmp(hi, lo)));
    printf("%d\n", sgn(ft_strcmp(lo, hi)));
    return 0;
}
