#include <stdio.h>
int ft_str_is_lowercase(char *str);
int main(void)
{
    printf("%d\n", ft_str_is_lowercase(""));
    printf("%d\n", ft_str_is_lowercase("abc"));
    printf("%d\n", ft_str_is_lowercase("abC"));
    return 0;
}
