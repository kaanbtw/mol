#include <stdio.h>
void ft_advanced_sort_string_tab(char **tab, int (*cmp)(char *, char *));
static int bylen(char *a, char *b){ int na=0, nb=0; while(a[na])na++; while(b[nb])nb++; return na - nb; }
static int rev(char *a, char *b){ int i=0; while(a[i] && a[i]==b[i]) i++; return (unsigned char)b[i] - (unsigned char)a[i]; }
int main(void){
    char *e[] = {0};
    ft_advanced_sort_string_tab(e, bylen);
    printf("empty\n");
    char *o[] = {"z", 0};
    ft_advanced_sort_string_tab(o, bylen);
    printf("%s\n", o[0]);
    char *t[] = {"bb", "aa", "c", 0};
    ft_advanced_sort_string_tab(t, bylen);
    printf("%s %s %s\n", t[0], t[1], t[2]);
    char *r[] = {"a", "c", "b", 0};
    ft_advanced_sort_string_tab(r, rev);
    printf("%s %s %s\n", r[0], r[1], r[2]);
    return 0;
}
