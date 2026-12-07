#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_list_clear(t_list *begin, void (*free_fct)(void *));
static int hits;
static void freef(void *p){ free(p); hits++; }
static char *sdup(char *s){ int n=0,i=0; char *d; while(s[n])n++; d=malloc((unsigned)n+1); while(i<=n){d[i]=s[i];i++;} return d; }
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
int main(void){
    t_list *h = mk(sdup("x"), mk(sdup("y"), 0));
    ft_list_clear(h, freef);
    printf("%d\n", hits);
    return 0;
}
