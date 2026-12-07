#include <stdio.h>
unsigned int ft_strlcat(char *d, char *s, unsigned int n);
int main(void){
    char b0[32] = "hello"; printf("%u [%s]\n", ft_strlcat(b0, "!", 10), b0);
    char b1[32] = "ab"; printf("%u [%s]\n", ft_strlcat(b1, "xyz", 0), b1);
    char b2[32] = "abcd"; printf("%u [%s]\n", ft_strlcat(b2, "Z", 4), b2);
    char b3[32] = ""; printf("%u [%s]\n", ft_strlcat(b3, "hi", 4), b3);
    char b4[32] = "a"; printf("%u [%s]\n", ft_strlcat(b4, "", 8), b4);
    char b5[32] = "ab"; printf("%u [%s]\n", ft_strlcat(b5, "cdef", 5), b5);
    char b6[32] = "xy"; printf("%u [%s]\n", ft_strlcat(b6, "z", 3), b6);
    char b7[32] = "hi"; printf("%u [%s]\n", ft_strlcat(b7, "!", 3), b7);
    char b8[32] = ""; printf("%u [%s]\n", ft_strlcat(b8, "", 1), b8);
    char b9[32] = "cat"; printf("%u [%s]\n", ft_strlcat(b9, "dog", 16), b9);
return 0;}
