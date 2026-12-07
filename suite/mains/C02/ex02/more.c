#include <stdio.h>
int ft_str_is_alpha(char *s);

int main(void)
{
    printf("%d\n", ft_str_is_alpha(""));
    printf("%d\n", ft_str_is_alpha("a"));
    printf("%d\n", ft_str_is_alpha("Z"));
    printf("%d\n", ft_str_is_alpha("abcXYZ"));
    printf("%d\n", ft_str_is_alpha("abc"));
    printf("%d\n", ft_str_is_alpha("ABC"));
    printf("%d\n", ft_str_is_alpha("a b"));
    printf("%d\n", ft_str_is_alpha("a1"));
    printf("%d\n", ft_str_is_alpha("012"));
    printf("%d\n", ft_str_is_alpha("12a"));
    printf("%d\n", ft_str_is_alpha("-1"));
    printf("%d\n", ft_str_is_alpha(" "));
    printf("%d\n", ft_str_is_alpha("abC"));
    printf("%d\n", ft_str_is_alpha("Ab"));
    printf("%d\n", ft_str_is_alpha(" ~"));
    printf("%d\n", ft_str_is_alpha("hello"));
    printf("%d\n", ft_str_is_alpha("0"));
    return 0;
}
