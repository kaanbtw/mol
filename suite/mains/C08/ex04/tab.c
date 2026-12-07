#include "ft_stock_str.h"
#include <stdio.h>
#include <stdlib.h>
struct s_stock_str *ft_strs_to_tab(int ac, char **av);
int main(void){
    char *av[] = {"hello", "", "42"};
    t_stock_str *t = ft_strs_to_tab(3, av);
    int i = 0;
    while (t[i].str) {
        printf("%d [%s] [%s] %d\n", t[i].size, t[i].str, t[i].copy, t[i].str == av[i]);
        i++;
    }
    t[0].copy[0] = 'X';
    printf("after %s\n", av[0]);
    i = 0;
    while (t[i].str) { free(t[i].copy); i++; }
    free(t);
    return 0;
}
