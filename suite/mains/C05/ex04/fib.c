#include <stdio.h>
int ft_fibonacci(int index);
int main(void){
    printf("%d\n", ft_fibonacci(-1));
    printf("%d\n", ft_fibonacci(0));
    printf("%d\n", ft_fibonacci(1));
    printf("%d\n", ft_fibonacci(7));
    printf("%d\n", ft_fibonacci(10));
    return 0;
}
