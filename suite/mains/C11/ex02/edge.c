#include <stdio.h>
int ft_any(char **tab, int (*f)(char *));
static int has_a(char *s){ int i=0; while(s[i]){ if(s[i]=='a') return 1; i++; } return 0; }
int main(void){
    char *t[] = {"a", "b", 0};
    char *u[] = {"b", "xa", 0};
    char *v[] = {"", "", 0};
    char *w[] = {"b", "b", "a", 0};
    printf("%d\n%d\n%d\n%d\n", ft_any(t, has_a), ft_any(u, has_a), ft_any(v, has_a), ft_any(w, has_a));
    return 0;
}
