#include <stdio.h>
int ft_str_is_uppercase(char *s);

int main(void)
{
    printf("%d\n", ft_str_is_uppercase(""));
    printf("%d\n", ft_str_is_uppercase("a"));
    printf("%d\n", ft_str_is_uppercase("Z"));
    printf("%d\n", ft_str_is_uppercase("abcXYZ"));
    printf("%d\n", ft_str_is_uppercase("abc"));
    printf("%d\n", ft_str_is_uppercase("ABC"));
    printf("%d\n", ft_str_is_uppercase("a b"));
    printf("%d\n", ft_str_is_uppercase("a1"));
    printf("%d\n", ft_str_is_uppercase("012"));
    printf("%d\n", ft_str_is_uppercase("12a"));
    printf("%d\n", ft_str_is_uppercase("-1"));
    printf("%d\n", ft_str_is_uppercase(" "));
    printf("%d\n", ft_str_is_uppercase("abC"));
    printf("%d\n", ft_str_is_uppercase("Ab"));
    printf("%d\n", ft_str_is_uppercase(" ~"));
    printf("%d\n", ft_str_is_uppercase("hello"));
    printf("%d\n", ft_str_is_uppercase("0"));
    return 0;
}
