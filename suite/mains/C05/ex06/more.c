#include <stdio.h>
int ft_is_prime(int n);

int main(void)
{
    printf("%d\n", ft_is_prime(-5));
    printf("%d\n", ft_is_prime(0));
    printf("%d\n", ft_is_prime(1));
    printf("%d\n", ft_is_prime(2));
    printf("%d\n", ft_is_prime(3));
    printf("%d\n", ft_is_prime(4));
    printf("%d\n", ft_is_prime(9));
    printf("%d\n", ft_is_prime(15));
    printf("%d\n", ft_is_prime(17));
    printf("%d\n", ft_is_prime(18));
    printf("%d\n", ft_is_prime(19));
    printf("%d\n", ft_is_prime(25));
    printf("%d\n", ft_is_prime(97));
    printf("%d\n", ft_is_prime(100));
    printf("%d\n", ft_is_prime(121));
    return 0;
}
