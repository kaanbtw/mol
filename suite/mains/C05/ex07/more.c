#include <stdio.h>
int ft_find_next_prime(int n);

int main(void)
{
    printf("%d\n", ft_find_next_prime(-10));
    printf("%d\n", ft_find_next_prime(0));
    printf("%d\n", ft_find_next_prime(1));
    printf("%d\n", ft_find_next_prime(2));
    printf("%d\n", ft_find_next_prime(3));
    printf("%d\n", ft_find_next_prime(8));
    printf("%d\n", ft_find_next_prime(14));
    printf("%d\n", ft_find_next_prime(20));
    printf("%d\n", ft_find_next_prime(24));
    printf("%d\n", ft_find_next_prime(90));
    printf("%d\n", ft_find_next_prime(96));
    return 0;
}
