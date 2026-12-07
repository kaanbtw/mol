#include <stdio.h>
int ft_str_is_numeric(char *s);

int main(void)
{
    printf("%d\n", ft_str_is_numeric(""));
    printf("%d\n", ft_str_is_numeric("a"));
    printf("%d\n", ft_str_is_numeric("Z"));
    printf("%d\n", ft_str_is_numeric("abcXYZ"));
    printf("%d\n", ft_str_is_numeric("abc"));
    printf("%d\n", ft_str_is_numeric("ABC"));
    printf("%d\n", ft_str_is_numeric("a b"));
    printf("%d\n", ft_str_is_numeric("a1"));
    printf("%d\n", ft_str_is_numeric("012"));
    printf("%d\n", ft_str_is_numeric("12a"));
    printf("%d\n", ft_str_is_numeric("-1"));
    printf("%d\n", ft_str_is_numeric(" "));
    printf("%d\n", ft_str_is_numeric("abC"));
    printf("%d\n", ft_str_is_numeric("Ab"));
    printf("%d\n", ft_str_is_numeric(" ~"));
    printf("%d\n", ft_str_is_numeric("hello"));
    printf("%d\n", ft_str_is_numeric("0"));
    return 0;
}
