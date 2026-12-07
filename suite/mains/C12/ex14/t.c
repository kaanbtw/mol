#include "ft_list.h"
#include <stdio.h>
#include <stdlib.h>
void ft_list_sort(t_list **begin, int (*cmp)());
static t_list *mk(void *d, t_list *n){ t_list *p=malloc(sizeof(*p)); p->data=d; p->next=n; return p; }
static int cmp(void *a, void *b){ return ((char *)a)[0] - ((char *)b)[0]; }
int main(void){
    t_list *h = mk("c", mk("a", mk("b", 0)));
    t_list *head = h;
    ft_list_sort(&h, cmp);
    printf("%d %s %s %s\n", head == h, (char *)h->data, (char *)h->next->data, (char *)h->next->next->data);
    free(h->next->next); free(h->next); free(h);
    return 0;
}
