#include <stdio.h>
#include <stdlib.h>
char *ft_convert_base(char *nbr, char *from, char *to);
static void show(char *s){ if (!s) printf("NULL\n"); else { printf("%s\n", s); free(s); } }
int main(void){
    show(ft_convert_base("  --101010", "01", "0123456789"));
    show(ft_convert_base("-ff", "0123456789abcdef", "0123456789"));
    show(ft_convert_base("0", "0123456789", "01"));
    show(ft_convert_base("42", "0123456789", "0"));
    show(ft_convert_base("-2147483648", "0123456789", "0123456789"));
    return 0;
}
