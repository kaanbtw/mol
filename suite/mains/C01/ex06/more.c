#include <stdio.h>
int ft_strlen(char *s);

int main(void)
{
    printf("%d\n", ft_strlen(""));
    printf("%d\n", ft_strlen("a"));
    printf("%d\n", ft_strlen("hello"));
    printf("%d\n", ft_strlen(" "));
    printf("%d\n", ft_strlen("0"));
    printf("%d\n", ft_strlen("abc def"));
    printf("%d\n", ft_strlen("xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"));
    printf("%d\n", ft_strlen("\t"));
    printf("%d\n", ft_strlen("line"));
    return 0;
}
