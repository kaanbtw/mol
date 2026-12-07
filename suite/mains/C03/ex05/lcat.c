#include <stdio.h>
unsigned int ft_strlcat(char *d, char *s, unsigned int n);
int main(void){
    char a[16] = "hello";
    char b[8] = "hello";
    char c[8] = "hi";
    printf("%u [%s]\n", ft_strlcat(a, "!", 10), a);
    printf("%u [%s]\n", ft_strlcat(b, "XY", 5), b);
    printf("%u [%s]\n", ft_strlcat(c, "world", 4), c);
    return 0;
}
