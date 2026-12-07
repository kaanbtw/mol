#include <stdio.h>
unsigned int ft_strlcpy(char *d, char *s, unsigned int n);
int main(void){
    char d[8]; unsigned int r;
    r = ft_strlcpy(d, "hello", 8);
    printf("%u [%s]\n", r, d);
    r = ft_strlcpy(d, "hello", 3);
    printf("%u [%s]\n", r, d);
    r = ft_strlcpy(d, "ab", 0);
    printf("%u\n", r);
    return 0;
}
