#include <stdio.h>
int ft_str_is_uppercase(char *str);
int main(void)
{
    printf("%d\n", ft_str_is_uppercase(""));
    printf("%d\n", ft_str_is_uppercase("ABC"));
    printf("%d\n", ft_str_is_uppercase("Ab"));
    return 0;
}
