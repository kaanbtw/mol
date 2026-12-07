#include "ft.h"
#include "ft.h"
#include <stdio.h>
void ft_putchar(char c){(void)c;}
void ft_swap(int *a, int *b){int t=*a;*a=*b;*b=t;}
void ft_putstr(char *s){(void)s;}
int ft_strlen(char *s){int i=0;while(s[i])i++;return i;}
int ft_strcmp(char *a, char *b){(void)a;(void)b;return 0;}
int main(void){
    int x=1, y=2;
    ft_swap(&x, &y);
    if (ft_strlen("hi") == 2 && x == 2 && y == 1)
        printf("OK\n");
    else
        printf("KO\n");
    return 0;
}
