#include <stdio.h>
int ft_str_is_printable(char *s);

int main(void)
{
    printf("%d\n", ft_str_is_printable(""));
    printf("%d\n", ft_str_is_printable("a"));
    printf("%d\n", ft_str_is_printable("Z"));
    printf("%d\n", ft_str_is_printable("abcXYZ"));
    printf("%d\n", ft_str_is_printable("abc"));
    printf("%d\n", ft_str_is_printable("ABC"));
    printf("%d\n", ft_str_is_printable("a b"));
    printf("%d\n", ft_str_is_printable("a1"));
    printf("%d\n", ft_str_is_printable("012"));
    printf("%d\n", ft_str_is_printable("12a"));
    printf("%d\n", ft_str_is_printable("-1"));
    printf("%d\n", ft_str_is_printable(" "));
    printf("%d\n", ft_str_is_printable("abC"));
    printf("%d\n", ft_str_is_printable("Ab"));
    printf("%d\n", ft_str_is_printable(" ~"));
    printf("%d\n", ft_str_is_printable("hello"));
    printf("%d\n", ft_str_is_printable("0"));
    return 0;
}
