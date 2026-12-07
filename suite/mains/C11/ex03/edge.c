#include <stdio.h>
int ft_count_if(char **tab, int length, int (*f)(char *));
static int has_a(char *s){ int i=0; while(s[i]){ if(s[i]=='a') return 1; i++; } return 0; }
int main(void){
    char *t[] = {"a", "a", "a", "b"};
    printf("%d\n%d\n%d\n", ft_count_if(t, 4, has_a), ft_count_if(t, 2, has_a), ft_count_if(t + 3, 1, has_a));
    return 0;
}
