#include <stdio.h>
void ft_sort_string_tab(char **tab);

int main(void)
{
    char *t0[]={"b", "a", "c", 0}; ft_sort_string_tab(t0); printf("%s %s %s\n", t0[0], t0[1], t0[2]);
    char *t1[]={"a", 0}; ft_sort_string_tab(t1); printf("%s\n", t1[0]);
    char *t2[]={"z", "y", "x", "w", 0}; ft_sort_string_tab(t2); printf("%s %s %s %s\n", t2[0], t2[1], t2[2], t2[3]);
    char *t3[]={"aa", "a", "aaa", 0}; ft_sort_string_tab(t3); printf("%s %s %s\n", t3[0], t3[1], t3[2]);
    char *t4[]={"b", "b", "a", 0}; ft_sort_string_tab(t4); printf("%s %s %s\n", t4[0], t4[1], t4[2]);
    char *t5[]={"10", "2", "1", 0}; ft_sort_string_tab(t5); printf("%s %s %s\n", t5[0], t5[1], t5[2]);
    return 0;
}
