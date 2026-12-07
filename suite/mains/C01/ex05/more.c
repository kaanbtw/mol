#include <unistd.h>
void ft_putstr(char *s);
int main(void){
    ft_putstr(""); write(1, "\n", 1);
    ft_putstr("A"); write(1, "\n", 1);
    ft_putstr("Hello"); write(1, "\n", 1);
    ft_putstr(" "); write(1, "\n", 1);
    ft_putstr("xyz"); write(1, "\n", 1);
return 0;}
