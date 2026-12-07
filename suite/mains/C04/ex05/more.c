#include <stdio.h>
int ft_atoi_base(char *s, char *b);

int main(void)
{
    printf("%d\n", ft_atoi_base("101010", "01"));
    printf("%d\n", ft_atoi_base("  --+-101010", "01"));
    printf("%d\n", ft_atoi_base("ff", "0123456789abcdef"));
    printf("%d\n", ft_atoi_base("42", "0"));
    printf("%d\n", ft_atoi_base("bca", "abc"));
    printf("%d\n", ft_atoi_base("-2147483648", "0123456789"));
    printf("%d\n", ft_atoi_base("  +++7", "0123456789"));
    printf("%d\n", ft_atoi_base("poney", "poneyvif"));
    printf("%d\n", ft_atoi_base("  -+-+0", "01"));
    printf("%d\n", ft_atoi_base("zz", "0123456789"));
    printf("%d\n", ft_atoi_base("", "01"));
    printf("%d\n", ft_atoi_base("  --", "01"));
    return 0;
}
