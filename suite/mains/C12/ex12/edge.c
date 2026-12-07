#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
__attribute__((unused)) static t_list *mk(void *d, t_list *n){ t_list *p = malloc(sizeof(*p)); p->data = d; p->next = n; return p; }
__attribute__((unused)) static void fr(t_list *h){ while (h) { t_list *n = h->next; free(h); h = n; } }

void ft_list_remove_if(t_list **begin, void *data_ref, int (*cmp)(), void (*free_fct)(void *));
static int hits;
static void freef(void *p){ (void)p; hits++; }
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
int main(void){
    t_list *h = 0;
    hits = 0;
    ft_list_remove_if(&h, "a", cmp, freef);
    printf("%d %d\n", hits, h == 0);
    hits = 0;
    h = mk("b", mk("c", 0));
    ft_list_remove_if(&h, "a", cmp, freef);
    printf("%d %s %s\n", hits, (char *)h->data, (char *)h->next->data);
    fr(h);
    hits = 0;
    h = mk("a", mk("b", 0));
    ft_list_remove_if(&h, "a", cmp, freef);
    printf("%d %s %d\n", hits, (char *)h->data, h->next == 0);
    fr(h);
    hits = 0;
    h = mk("a", mk("a", 0));
    ft_list_remove_if(&h, "a", cmp, freef);
    printf("%d %d\n", hits, h == 0);
    hits = 0;
    h = mk("b", mk("a", mk("c", 0)));
    ft_list_remove_if(&h, "a", cmp, freef);
    printf("%d %s %s %d\n", hits, (char *)h->data, (char *)h->next->data, h->next->next == 0);
    fr(h);
    return 0;
}
