#include <stdio.h>
void ft_advanced_sort_string_tab(char **tab, int (*cmp)(char *, char *));
static int bylen(char *a, char *b){ int na=0, nb=0; while(a[na])na++; while(b[nb])nb++; return na-nb; }
int main(void){
    char *t[] = {"ccc", "a", "bb", 0};
    ft_advanced_sort_string_tab(t, bylen);
    printf("%s %s %s\n", t[0], t[1], t[2]);
    return 0;
}
