#include <stdio.h>
int ft_count_if(char **tab, int length, int (*f)(char *));
static int has_a(char *s){ int i=0; while(s[i]){ if(s[i]=='a') return 1; i++; } return 0; }
int main(void){
    char *t[] = {"a", "bb", "a"};
    printf("%d\n%d\n", ft_count_if(t, 3, has_a), ft_count_if(t, 0, has_a));
    return 0;
}
