#include "ft_stock_str.h"
#include <stdio.h>
void ft_show_tab(struct s_stock_str *par);
int main(void){
    char hi[] = "hi";
    char HI[] = "HI";
    t_stock_str neg[2];
    neg[0].size = -42; neg[0].str = hi; neg[0].copy = HI;
    neg[1].str = 0;
    ft_show_tab(neg);
    t_stock_str none[1];
    none[0].str = 0;
    ft_show_tab(none);
    printf("END\n");
    fflush(stdout);
    char s[] = "abcd";
    char c[] = "copy";
    t_stock_str big[2];
    big[0].size = 100; big[0].str = s; big[0].copy = c;
    big[1].str = 0;
    ft_show_tab(big);
    return 0;
}
