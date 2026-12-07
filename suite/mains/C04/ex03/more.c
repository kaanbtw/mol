#include <stdio.h>
int ft_atoi(char *s);

int main(void)
{
    printf("%d\n", ft_atoi("42"));
    printf("%d\n", ft_atoi("  42"));
    printf("%d\n", ft_atoi("\t+42abc"));
    printf("%d\n", ft_atoi("++42"));
    printf("%d\n", ft_atoi("  -0012"));
    printf("%d\n", ft_atoi("-2147483648"));
    printf("%d\n", ft_atoi("2147483647"));
    printf("%d\n", ft_atoi(""));
    printf("%d\n", ft_atoi("  -"));
    printf("%d\n", ft_atoi("+-12"));
    printf("%d\n", ft_atoi(" -+12"));
    printf("%d\n", ft_atoi("   0"));
    printf("%d\n", ft_atoi("000"));
    printf("%d\n", ft_atoi("  +0x10"));
    printf("%d\n", ft_atoi("\n\015 7"));
    printf("%d\n", ft_atoi("-0"));
    printf("%d\n", ft_atoi("+0"));
    printf("%d\n", ft_atoi("  2147483646rest"));
    return 0;
}
