#include <stdio.h>
int ft_str_is_numeric(char *str);
int main(void)
{
    printf("%d\n", ft_str_is_numeric(""));
    printf("%d\n", ft_str_is_numeric("012"));
    printf("%d\n", ft_str_is_numeric("12a"));
    printf("%d\n", ft_str_is_numeric("-1"));
    return 0;
}
