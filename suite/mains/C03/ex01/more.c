#include <stdio.h>
int ft_strncmp(char *a, char *b, unsigned int n);
static int sgn(int n){return n<0?-1:n>0?1:0;}
int main(void){
    printf("%d\n", sgn(ft_strncmp("abc", "abd", 2)));
    printf("%d\n", sgn(ft_strncmp("abc", "abd", 3)));
    printf("%d\n", sgn(ft_strncmp("abc", "xyz", 0)));
    printf("%d\n", sgn(ft_strncmp("ab", "abc", 3)));
    printf("%d\n", sgn(ft_strncmp("abc", "abc", 10)));
    printf("%d\n", sgn(ft_strncmp("a", "b", 1)));
    printf("%d\n", sgn(ft_strncmp("", "a", 1)));
    printf("%d\n", sgn(ft_strncmp("abc", "abc", 1)));
    return 0;
}
