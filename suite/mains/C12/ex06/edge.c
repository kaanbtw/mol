#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_list *mk(void *d, t_list *n){ t_list *p = malloc(sizeof(*p)); p->data = d; p->next = n; return p; }
__attribute__((unused)) static void fr(t_list *h){ while (h) { t_list *n = h->next; free(h); h = n; } }

void ft_list_clear(t_list *begin, void (*free_fct)(void *));
static int hits;
static void freef(void *p){ (void)p; hits++; }
int main(void){
    hits = 0;
    ft_list_clear(0, freef);
    printf("%d\n", hits);
    hits = 0;
    t_list *h = mk("a", 0);
    ft_list_clear(h, freef);
    printf("%d\n", hits);
    hits = 0;
    h = mk("a", mk("b", mk("c", 0)));
    ft_list_clear(h, freef);
    printf("%d\n", hits);
    return 0;
}
