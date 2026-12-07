#include <stdio.h>
int ft_str_is_lowercase(char *s);

int main(void)
{
    printf("%d\n", ft_str_is_lowercase(""));
    printf("%d\n", ft_str_is_lowercase("a"));
    printf("%d\n", ft_str_is_lowercase("Z"));
    printf("%d\n", ft_str_is_lowercase("abcXYZ"));
    printf("%d\n", ft_str_is_lowercase("abc"));
    printf("%d\n", ft_str_is_lowercase("ABC"));
    printf("%d\n", ft_str_is_lowercase("a b"));
    printf("%d\n", ft_str_is_lowercase("a1"));
    printf("%d\n", ft_str_is_lowercase("012"));
    printf("%d\n", ft_str_is_lowercase("12a"));
    printf("%d\n", ft_str_is_lowercase("-1"));
    printf("%d\n", ft_str_is_lowercase(" "));
    printf("%d\n", ft_str_is_lowercase("abC"));
    printf("%d\n", ft_str_is_lowercase("Ab"));
    printf("%d\n", ft_str_is_lowercase(" ~"));
    printf("%d\n", ft_str_is_lowercase("hello"));
    printf("%d\n", ft_str_is_lowercase("0"));
    return 0;
}
