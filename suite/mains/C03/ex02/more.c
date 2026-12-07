#include <stdio.h>
char *ft_strcat(char *d, char *s);

int main(void)
{
    char d0[32]="ab"; printf("%s\n", ft_strcat(d0, "cd"));
    char d1[32]=""; printf("%s\n", ft_strcat(d1, "z"));
    char d2[32]="hello"; printf("%s\n", ft_strcat(d2, ""));
    char d3[32]="x"; printf("%s\n", ft_strcat(d3, "yz"));
    return 0;
}
