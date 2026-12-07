#include "ft_stock_str.h"
#include <stdio.h>
#include <stdlib.h>
struct s_stock_str *ft_strs_to_tab(int ac, char **av);
int main(void){
    char *av[] = {"hello", "x"};
    t_stock_str *z = ft_strs_to_tab(0, av);
    printf("%d\n", z && z[0].str == 0);
    free(z);
    char *one[] = {"x"};
    t_stock_str *t = ft_strs_to_tab(1, one);
    printf("%d [%s] [%s] %d %d\n", t[0].size, t[0].str, t[0].copy, t[0].str == one[0], t[1].str == 0);
    t[0].copy[0] = 'Q';
    printf("%s\n", one[0]);
    free(t[0].copy);
    free(t);
    return 0;
}
