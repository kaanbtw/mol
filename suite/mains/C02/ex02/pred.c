#include <stdio.h>
int ft_str_is_alpha(char *str);
int main(void)
{
    printf("%d\n", ft_str_is_alpha(""));
    printf("%d\n", ft_str_is_alpha("abcXYZ"));
    printf("%d\n", ft_str_is_alpha("a b"));
    printf("%d\n", ft_str_is_alpha("a1"));
    return 0;
}
