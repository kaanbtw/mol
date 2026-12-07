#include "ft_stock_str.h"
void ft_show_tab(struct s_stock_str *par);
int main(void){
    char hi[] = "hi";
    char HI[] = "HI";
    char empty[] = "";
    t_stock_str tab[3];
    tab[0].size = 2; tab[0].str = hi; tab[0].copy = HI;
    tab[1].size = 0; tab[1].str = empty; tab[1].copy = empty;
    tab[2].size = 0; tab[2].str = 0; tab[2].copy = 0;
    ft_show_tab(tab);
    return 0;
}
