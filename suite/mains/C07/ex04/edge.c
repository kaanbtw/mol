#include <stdio.h>
#include <stdlib.h>
char *ft_convert_base(char *nbr, char *from, char *to);
static void show(char *s){ if (!s) printf("NULL\n"); else { printf("%s\n", s); free(s); } }
int main(void){
    show(ft_convert_base("1010", "01", "0123456789"));
    show(ft_convert_base("  +ff", "0123456789abcdef", "01"));
    show(ft_convert_base("0", "01", "0123456789abcdef"));
    show(ft_convert_base("", "01", "01"));
    show(ft_convert_base("42", "0123456789", "+01"));
    show(ft_convert_base("42", "0123456789", "00"));
    show(ft_convert_base("  ---10", "01", "0123456789"));
    show(ft_convert_base("zz", "0123456789abcdef", "0123456789"));
    show(ft_convert_base("10", "0123456789", "poneyvif"));
    show(ft_convert_base("\t2", "0123456789", "01"));
    show(ft_convert_base(0, "01", "01"));
return 0;}
