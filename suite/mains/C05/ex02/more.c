#include <stdio.h>
int ft_iterative_power(int n, int p);

int main(void)
{
    printf("%d\n", ft_iterative_power(2, 0));
    printf("%d\n", ft_iterative_power(2, 1));
    printf("%d\n", ft_iterative_power(2, 10));
    printf("%d\n", ft_iterative_power(0, 0));
    printf("%d\n", ft_iterative_power(0, 5));
    printf("%d\n", ft_iterative_power(5, 0));
    printf("%d\n", ft_iterative_power(-2, 0));
    printf("%d\n", ft_iterative_power(-2, 1));
    printf("%d\n", ft_iterative_power(-2, 2));
    printf("%d\n", ft_iterative_power(-2, 3));
    printf("%d\n", ft_iterative_power(-2, 4));
    printf("%d\n", ft_iterative_power(3, 5));
    printf("%d\n", ft_iterative_power(1, -1));
    printf("%d\n", ft_iterative_power(-3, -2));
    printf("%d\n", ft_iterative_power(10, 3));
    return 0;
}
