#include <stdio.h>
void ft_putchar(char c);
void ft_swap(int *a, int *b);
void ft_putstr(char *s);
int ft_strlen(char *s);
int ft_strcmp(char *a, char *b);
int main(void){
    int x = 1, y = 2;
    ft_swap(&x, &y);
    ft_putchar('A');
    ft_putstr("B");
    printf(" %d %d %d\n", ft_strlen("hi"), ft_strcmp("a", "a"), x + y);
    return 0;
}
