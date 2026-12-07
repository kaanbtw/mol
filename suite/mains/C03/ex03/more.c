#include <stdio.h>
char *ft_strncat(char *d, char *s, unsigned int n);

int main(void)
{
    char d0[32]="ab"; printf("%s\n", ft_strncat(d0, "cdef", 2));
    char d1[32]="ab"; printf("%s\n", ft_strncat(d1, "Z", 0));
    char d2[32]=""; printf("%s\n", ft_strncat(d2, "hi", 1));
    char d3[32]="xy"; printf("%s\n", ft_strncat(d3, "z", 5));
    char d4[32]="ab"; printf("%s\n", ft_strncat(d4, "cd", 1));
    return 0;
}
