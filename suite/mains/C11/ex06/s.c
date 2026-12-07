#include <stdio.h>
void ft_sort_string_tab(char **tab);
int main(void){
    char *t[] = {"b", "a", "c", 0};
    char *o[] = {"z", 0};
    char *e[] = {0};
    ft_sort_string_tab(t);
    ft_sort_string_tab(o);
    ft_sort_string_tab(e);
    printf("%s %s %s\n%s\n", t[0], t[1], t[2], o[0]);
    return 0;
}
